//! What the app does on the Mac apart from the window: settings that macOS follows, the shortcut,
//! the quick panel, opening at login and quitting.

use crate::commands::{Safe, main_part};
use crate::error::{AppError, Result};
use crate::macos::login_item::{self, LoginItem};
use crate::macos::{clipboard, panel, paste};
use crate::settings::{Language, Settings, Shortcut};
use crate::vault::Part;
use crate::{MAIN, menu, show, tray, update};
use serde::Deserialize;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut as Keys};

/// How long a window that does not answer can hold the app.
const PATIENCE: Duration = Duration::from_secs(3);
/// The app in front needs a moment to get the keyboard back, and another one to read the clipboard.
const TURN: Duration = Duration::from_millis(180);
const READ: Duration = Duration::from_millis(900);

/// macOS opened the app at login: the first time, the window is not shown.
pub struct Quiet(pub AtomicBool);

/// The window heard that the user wants to quit, and decides.
#[derive(Default)]
pub struct Leaving(AtomicBool);

/// The interface is drawn.
#[tauri::command]
pub fn ready(app: AppHandle, quiet: State<Quiet>) {
    if !quiet.0.swap(false, Ordering::SeqCst) {
        show(&app);
    }
    #[cfg(debug_assertions)]
    if let Some(script) = std::env::var_os("VAULT_SCRIPT").and_then(|file| std::fs::read_to_string(file).ok())
        && let Some(window) = app.get_webview_window(MAIN)
    {
        // macOS pauses a window that is fully covered.
        let _ = window.set_always_on_top(true);
        let _ = window.eval(script);
    }
}

#[tauri::command(async)]
pub fn settings(safe: State<Safe>) -> Settings {
    safe.settings()
}

#[tauri::command(async)]
pub fn save_settings(app: AppHandle, safe: State<Safe>, settings: Settings) -> Result<()> {
    let old = safe.settings();
    // Nobody makes the vault less safe while its owner is away.
    let guards = |one: &Settings| (one.lock_after, one.clear_after, one.paste);
    if guards(&old) != guards(&settings) && !safe.with(|vault| Ok(vault.is_open())).unwrap_or(false) {
        return Err(AppError::new("locked", ""));
    }
    if old.shortcut != settings.shortcut {
        if safe.fictional {
            settings.shortcut.as_ref().map(read_keys).transpose()?;
        } else {
            set_shortcut(&app, old.shortcut.as_ref(), settings.shortcut.as_ref())?;
        }
    }
    // These two only change here, not in the interface.
    let next = safe.set(|now| *now = Settings { welcomed: old.welcomed, backup: now.backup, ..settings })?;
    set_menus(&app, next);
    let _ = app.emit("settings-changed", ());
    Ok(())
}

/// The first time only: takes the language of the Mac.
#[tauri::command(async)]
pub fn welcome(app: AppHandle, safe: State<Safe>, language: Language) -> Result<Settings> {
    let settings = safe.settings();
    if settings.welcomed {
        return Ok(settings);
    }
    let settings = safe.set(|settings| (settings.language, settings.welcomed) = (language, true))?;
    set_menus(&app, settings.clone());
    Ok(settings)
}

fn set_menus(app: &AppHandle, settings: Settings) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let _ = menu::set(&handle, settings.language);
        let _ = tray::update(&handle, &settings);
    });
}

fn read_keys(shortcut: &Shortcut) -> Result<Keys> {
    let keys = Keys::from_str(&shortcut.keys).map_err(|error| AppError::new("shortcut", error.to_string()))?;
    if keys.mods.is_empty() { Err(AppError::new("shortcut", "")) } else { Ok(keys) }
}

/// Registers the new shortcut before letting go of the old one, so a failure changes nothing.
pub fn set_shortcut(app: &AppHandle, old: Option<&Shortcut>, new: Option<&Shortcut>) -> Result<()> {
    let next = new.map(read_keys).transpose()?;
    let previous = old.and_then(|old| read_keys(old).ok());
    if previous == next {
        return Ok(());
    }
    let shortcuts = app.global_shortcut();
    if let Some(next) = next {
        shortcuts.register(next).map_err(|error| AppError::new("shortcut", error.to_string()))?;
    }
    if let Some(previous) = previous {
        // It fails if the old one never got registered, which is fine.
        let _ = shortcuts.unregister(previous);
    }
    Ok(())
}

/// Under the icon of the menu bar, or in the middle of the screen.
pub fn toggle_quick(app: &AppHandle, under: Option<tauri::Rect>) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(
        move || {
            if panel::is_visible(&handle) { panel::hide(&handle) } else { panel::show(&handle, under) }
        },
    );
}

#[tauri::command]
pub fn quick_ready(app: AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || panel::ready(&handle));
}

#[tauri::command]
pub fn hide_quick(app: AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || panel::hide(&handle));
}

/// From the quick panel to the same item in the window.
#[tauri::command]
pub fn open_in_main(app: AppHandle, id: Option<String>) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        panel::hide(&handle);
        show(&handle);
        if let Some(id) = id {
            let _ = handle.emit_to(MAIN, "open-item", id);
        }
    });
}

#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Which {
    /// The password, or what each kind has instead.
    Main,
    /// The user name, or the first thing that can be seen.
    Name,
}

/// From the quick panel: copies, or writes it in the app in front if that is on.
#[tauri::command(async)]
pub fn quick_use(app: AppHandle, safe: State<Safe>, id: String, which: Which) -> Result<bool> {
    let text = safe.with(|vault| {
        let item = vault.item(&id)?;
        let first = item.fields.iter().find(|field| field.kind != crate::model::FieldKind::Secret && !field.value.is_empty());
        let part = match (which, first) {
            (Which::Name, Some(field)) => Part::Field(field.id.clone()),
            (Which::Name, None) => return Err(AppError::new("nothing", "")),
            _ => main_part(item),
        };
        vault.secret(&id, &part)
    })?;
    let settings = safe.settings();
    if !settings.paste || safe.fictional {
        clipboard::copy(&app, text, settings.clear_after);
        return Ok(false);
    }
    if !paste::is_trusted() {
        return Err(AppError::new("trust", ""));
    }
    clipboard::copy(&app, text, settings.clear_after);
    hide_quick(app.clone());
    std::thread::sleep(TURN);
    paste::send_command_v();
    std::thread::sleep(READ);
    // It is already where it was needed.
    clipboard::clear(&app);
    Ok(true)
}

#[tauri::command]
pub fn is_trusted() -> bool {
    paste::is_trusted()
}

/// Shows the window of macOS that leads to Accessibility.
#[tauri::command]
pub fn ask_for_trust(safe: State<Safe>) {
    if !safe.fictional {
        paste::ask_for_trust();
    }
}

#[tauri::command]
pub fn login_status() -> LoginItem {
    login_item::status()
}

#[tauri::command]
pub fn set_login(on: bool) -> Result<LoginItem> {
    login_item::set(on)
}

/// From the menu. The interface asks if something is not saved, and then calls `quit`.
pub fn ask_to_quit(app: &AppHandle) {
    app.state::<Leaving>().0.store(false, Ordering::SeqCst);
    let _ = app.emit_to(MAIN, "menu", "quit");
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(PATIENCE);
        if !handle.state::<Leaving>().0.load(Ordering::SeqCst) {
            handle.exit(0);
        }
    });
}

/// The window will answer. If it has a question, it has to be seen.
#[tauri::command]
pub fn leaving(app: AppHandle, state: State<Leaving>, asks: bool) {
    state.0.store(true, Ordering::SeqCst);
    if asks {
        show(&app);
    }
}

#[tauri::command(async)]
pub fn quit(app: AppHandle, safe: State<Safe>) {
    // Waits for a change that is being written.
    let _ = safe.with(|_| Ok(()));
    app.exit(0);
}

/// After an update.
#[tauri::command(async)]
pub fn restart(app: AppHandle, safe: State<Safe>) {
    if update::is_installed(&app) {
        let _ = safe.with(|_| Ok(()));
        app.request_restart();
    }
}

/// The result of `VAULT_SCRIPT`, for `scripts/test-app.mjs`.
#[cfg(debug_assertions)]
#[tauri::command]
pub fn test_report(app: AppHandle, text: String, last: bool) {
    println!("{text}");
    if last {
        app.exit(0);
    }
}

/// Opens the quick panel and runs something in it, for the tests.
#[cfg(debug_assertions)]
#[tauri::command]
pub fn test_quick(app: AppHandle, script: Option<String>) -> Result<bool> {
    if let Some(script) = script {
        let window = app.get_webview_window(panel::LABEL).ok_or_else(|| AppError::new("missing", ""))?;
        window.eval(script)?;
    } else {
        toggle_quick(&app, None);
    }
    Ok(panel::is_visible(&app))
}

#[cfg(debug_assertions)]
#[tauri::command]
pub fn test_clipboard() -> (Option<String>, Vec<String>) {
    clipboard::look()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_needs_a_modifier() {
        let keys = |keys: &str| read_keys(&Shortcut { keys: keys.into(), label: String::new() });
        assert!(keys("control+alt+KeyV").is_ok());
        assert!(keys("KeyV").is_err() && keys("nothing").is_err());
        assert!(read_keys(&Settings::default().shortcut.unwrap()).is_ok());
    }
}
