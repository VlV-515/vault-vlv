//! Finds, downloads and installs new versions of the app. The only code that uses the network.
//!
//! Every package must be signed with the key whose public half is in `tauri.conf.json`,
//! and for the version it claims to be. Without that key this module does nothing.

use crate::commands::Notes;
use crate::error::{AppError, Result};
use crate::{MAIN, macos, tray};
use serde::Serialize;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

const CHECK_TIMEOUT: Duration = Duration::from_secs(20);
const LOOK_EVERY: Duration = Duration::from_secs(6 * 3600);
/// How often it sees whether it is time to look, or whether the setting changed.
const TICK: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// Nothing is known, or the last search failed.
    #[default]
    Idle,
    /// Looking because the user asked.
    Checking,
    /// The user asked, and this is the newest version.
    Latest,
    Found,
    Downloading,
    /// Downloaded and verified. It waits for the user.
    Ready,
    Installing,
    /// In its place. The interface saves what is written and restarts the app.
    Installed,
}

/// What the interface shows.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Status {
    phase: Phase,
    version: Option<String>,
    /// Markdown.
    notes: String,
    percent: u8,
    error: Option<AppError>,
}

#[derive(Default)]
struct State {
    status: Status,
    /// The version found, and its package once it is downloaded.
    update: Option<(Update, Vec<u8>)>,
}

#[derive(Default)]
pub struct Updates(Mutex<State>);

fn lock(mutex: &Mutex<State>) -> MutexGuard<'_, State> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Version waiting for the user, if any.
pub fn version(app: &AppHandle) -> Option<String> {
    app.try_state::<Updates>().and_then(|updates| lock(&updates.0).status.version.clone())
}

/// Changes the state and tells the window and the menu bar.
fn change<T>(app: &AppHandle, work: impl FnOnce(&mut State) -> T) -> T {
    let (result, new_version) = {
        let updates = app.state::<Updates>();
        let mut state = lock(&updates.0);
        let before = state.status.version.clone();
        let result = work(&mut state);
        (result, before != state.status.version)
    };
    let _ = app.emit("update-changed", ());
    if new_version && let Ok(settings) = app.state::<Notes>().with(|store| store.settings()) {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            let _ = tray::update(&handle, &settings);
        });
    }
    result
}

/// Only a packaged app with a key can replace itself. With a fictional vault it does not:
/// the new copy could open over the real one.
fn available(app: &AppHandle) -> bool {
    let updater = app.config().plugins.0.get("updater");
    let has_key = updater.and_then(|u| u["pubkey"].as_str()).is_some_and(|key| !key.is_empty());
    has_key && macos::is_packaged() && !app.state::<Notes>().fictional
}

fn failed(error: Error) -> AppError {
    let code = match error {
        Error::Reqwest(_) | Error::Network(_) | Error::ReleaseNotFound => "update_network",
        Error::Minisign(_) | Error::Base64(_) | Error::SignedVersionMismatch { .. } | Error::MissingSignedVersion => {
            "update_signature"
        }
        _ => "update",
    };
    AppError::new(code, error.to_string())
}

/// Newest release, or `None` when this is the newest or there is none for this processor.
async fn find(app: &AppHandle) -> Result<Option<Update>> {
    if !available(app) {
        return Err(AppError::new("update_off", ""));
    }
    let updater = app.updater_builder().timeout(CHECK_TIMEOUT).build().map_err(failed)?;
    match updater.check().await {
        Ok(Some(mut update)) => {
            // The limit is for the question, not for a download over a slow connection.
            update.timeout = None;
            Ok(Some(update))
        }
        Ok(None) | Err(Error::TargetNotFound(_) | Error::TargetsNotFound(_)) => Ok(None),
        Err(error) => Err(failed(error)),
    }
}

/// Looks for a new version. Unless the user asked, it says nothing when there is none or it fails.
async fn look(app: &AppHandle, asked: bool) {
    let under_way = |phase| matches!(phase, Phase::Downloading | Phase::Ready | Phase::Installing | Phase::Installed);
    let busy = change(app, |state| {
        // One already on its way is not looked for again.
        let busy = state.status.phase == Phase::Checking || under_way(state.status.phase);
        if asked && !busy {
            state.status.phase = Phase::Checking;
            state.status.error = None;
        }
        busy
    });
    if busy {
        return;
    }
    let found = find(app).await;
    change(app, |state| {
        // Started while it was looking, or the user asked meanwhile and that search answers.
        if under_way(state.status.phase) || (!asked && state.status.phase == Phase::Checking) {
            return;
        }
        match found {
            Ok(Some(update)) => {
                state.status = Status {
                    phase: Phase::Found,
                    version: Some(update.version.clone()),
                    notes: update.body.clone().unwrap_or_default(),
                    ..Status::default()
                };
                state.update = Some((update, Vec::new()));
            }
            Ok(None) => {
                *state = State {
                    status: Status { phase: if asked { Phase::Latest } else { Phase::Idle }, ..Status::default() },
                    update: None,
                }
            }
            Err(error) if asked => {
                // What was found before is still good.
                state.status.phase = if state.update.is_some() { Phase::Found } else { Phase::Idle };
                state.status.error = Some(error);
            }
            Err(_) => {}
        }
    });
}

/// Looks when the app opens and every six hours, unless the user turned it off.
pub fn keep_looking(app: AppHandle) {
    if !available(&app) {
        return;
    }
    std::thread::spawn(move || {
        let mut last: Option<SystemTime> = None;
        loop {
            // A clock set back must not stop the searches.
            let due = last.is_none_or(|last| last.elapsed().map_or(true, |time| time >= LOOK_EVERY));
            // With settings that cannot be read, nobody said that it may.
            if due && app.state::<Notes>().with(|store| store.settings()).is_ok_and(|settings| settings.auto_update) {
                last = Some(SystemTime::now());
                tauri::async_runtime::block_on(look(&app, false));
            }
            std::thread::sleep(TICK);
        }
    });
}

/// Downloads the version found and verifies its signature.
async fn download(app: &AppHandle, update: &Update) -> Result<Vec<u8>> {
    let (mut done, mut last) = (0u64, 0u8);
    let on_chunk = |size: usize, total: Option<u64>| {
        done += size as u64;
        let percent = total.filter(|total| *total > 0).map_or(0, |total| (done * 100 / total).min(100) as u8);
        if percent != last {
            last = percent;
            change(app, |state| state.status.percent = percent);
        }
    };
    update.download(on_chunk, || {}).await.map_err(failed)
}

/// Replaces the app. The one that is open goes on until it restarts.
async fn install(update: Update, package: Vec<u8>) -> Result<()> {
    tauri::async_runtime::spawn_blocking(move || update.install(package).map_err(failed))
        .await
        .map_err(|error| AppError::new("update", error.to_string()))?
}

#[tauri::command]
pub fn update_status(app: AppHandle) -> Status {
    lock(&app.state::<Updates>().0).status.clone()
}

/// Looks because the user asked, without waiting for the answer.
#[tauri::command]
pub fn check_update(app: AppHandle) {
    tauri::async_runtime::spawn(async move { look(&app, true).await });
}

/// Downloads the version found if it is missing, and installs it.
#[tauri::command]
pub async fn install_update(app: AppHandle) {
    let start = change(&app, |state| {
        let ready = match state.status.phase {
            Phase::Found => false,
            Phase::Ready => true,
            _ => return None,
        };
        let update = state.update.clone()?;
        state.status.phase = if ready { Phase::Installing } else { Phase::Downloading };
        (state.status.percent, state.status.error) = (0, None);
        Some((update, ready))
    });
    let Some(((update, mut package), ready)) = start else { return };
    if !ready {
        package = match download(&app, &update).await {
            Ok(package) => package,
            Err(error) => return stop(&app, Phase::Found, error),
        };
        // Closed meanwhile: restarting now would be a surprise, so it waits.
        let watched = app.get_webview_window(MAIN).is_some_and(|window| window.is_visible().unwrap_or(false));
        change(&app, |state| {
            state.status.phase = if watched { Phase::Installing } else { Phase::Ready };
            state.update = Some((update.clone(), package.clone()));
        });
        if !watched {
            return;
        }
    }
    match install(update, package).await {
        Ok(()) => change(&app, |state| state.status.phase = Phase::Installed),
        Err(error) => stop(&app, Phase::Ready, error),
    }
}

/// The new version is in its place and waits for a restart.
pub fn is_installed(app: &AppHandle) -> bool {
    lock(&app.state::<Updates>().0).status.phase == Phase::Installed
}

fn stop(app: &AppHandle, phase: Phase, error: AppError) {
    change(app, |state| {
        state.status.phase = phase;
        state.status.error = Some(error);
    });
}
