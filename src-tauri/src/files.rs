//! Importing, backups and attachments. Paths come from the windows of macOS and stay here: the
//! interface never sees them.

use crate::commands::Safe;
use crate::error::{AppError, Result};
use crate::settings::Settings;
use crate::vault;
use crate::vault::{BIGGEST_FILE, now, write_whole};
use crate::{backup, import, macos, watch};
use serde::Serialize;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use zeroize::Zeroizing;

/// What was read and waits for an answer.
#[derive(Default)]
pub struct Waiting {
    csv: Mutex<Option<(PathBuf, import::Incoming)>>,
    backup: Mutex<Option<backup::Incoming>>,
}

fn hold<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Tests cannot use the windows of macOS to choose a file: this folder has them.
#[cfg(debug_assertions)]
fn chosen_by_test(name: &str) -> Option<PathBuf> {
    std::env::var_os("VAULT_FILES").map(|dir| PathBuf::from(dir).join(name))
}
#[cfg(not(debug_assertions))]
fn chosen_by_test(_: &str) -> Option<PathBuf> {
    None
}

/// `None` if the user cancels.
fn choose(app: &AppHandle, test: &str, kinds: Option<(&str, &[&str])>) -> Option<PathBuf> {
    chosen_by_test(test).or_else(|| {
        let dialog = app.dialog().file();
        let dialog = if let Some((name, extensions)) = kinds { dialog.add_filter(name, extensions) } else { dialog };
        dialog.blocking_pick_file()?.into_path().ok()
    })
}

/// `name` is only a suggestion. macOS asks before replacing.
fn save_as(app: &AppHandle, name: &str) -> Option<PathBuf> {
    let safe = |c: char| if matches!(c, '/' | ':' | '\\') || c.is_control() { '-' } else { c };
    let name: String = name.chars().map(safe).collect();
    chosen_by_test(&name).or_else(|| app.dialog().file().set_file_name(name).blocking_save_file()?.into_path().ok())
}

fn name_of(path: &Path) -> String {
    path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
}

fn read_up_to(path: &Path, limit: u64) -> Result<Zeroizing<Vec<u8>>> {
    let file = std::fs::File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(AppError::new("not_file", ""));
    }
    let mut bytes = Zeroizing::new(Vec::with_capacity(file.metadata()?.len().min(limit) as usize + 1));
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit { Err(AppError::new("big", "")) } else { Ok(bytes) }
}

#[derive(Serialize)]
pub struct Csv {
    name: String,
    #[serde(flatten)]
    info: import::Info,
}

#[tauri::command(async)]
pub fn choose_csv(app: AppHandle, safe: State<Safe>, waiting: State<Waiting>) -> Result<Option<Csv>> {
    let Some(path) = choose(&app, "import.csv", Some(("CSV", &["csv", "txt"]))) else { return Ok(None) };
    let mut incoming = import::Incoming::read(&read_up_to(&path, BIGGEST_FILE)?)?;
    let info = safe.with(|vault| incoming.info(vault))?;
    let name = name_of(&path);
    *hold(&waiting.csv) = Some((path, incoming));
    Ok(Some(Csv { name, info }))
}

#[tauri::command(async)]
pub fn import_csv(safe: State<Safe>, waiting: State<Waiting>, choices: Vec<Option<usize>>) -> Result<usize> {
    let waiting = hold(&waiting.csv);
    let (_, incoming) = waiting.as_ref().ok_or_else(|| AppError::new("missing", ""))?;
    safe.with(|vault| incoming.import(vault, &choices))
}

/// The file has every password in plain text. It goes to the Trash only when the user says so.
#[tauri::command(async)]
pub fn trash_csv(safe: State<Safe>, waiting: State<Waiting>) -> Result<()> {
    let (path, _) = hold(&waiting.csv).take().ok_or_else(|| AppError::new("missing", ""))?;
    discard(&safe, &path)
}

#[tauri::command(async)]
pub fn forget_csv(waiting: State<Waiting>) {
    *hold(&waiting.csv) = None;
}

/// The real Trash is never used for something fictional.
fn discard(safe: &Safe, path: &Path) -> Result<()> {
    if !safe.fictional {
        return macos::trash(path);
    }
    let trash = safe.dir.join("trash").join(crate::vault::new_id());
    std::fs::create_dir_all(&trash)?;
    Ok(std::fs::rename(path, trash.join(name_of(path)))?)
}

#[derive(Serialize)]
pub struct Exported {
    settings: Settings,
    /// Attachments that could not be read here.
    lost: Vec<String>,
}

/// Returns the settings with the date, or nothing if the user cancels.
#[tauri::command(async)]
pub fn export_backup(app: AppHandle, safe: State<Safe>, name: String) -> Result<Option<Exported>> {
    let Some(mut path) = save_as(&app, &format!("{name}.vaultvlv")) else { return Ok(None) };
    if path.extension().is_none_or(|one| !one.eq_ignore_ascii_case("vaultvlv")) {
        // macOS asked about another name, so this one must not replace anything.
        path = path.with_file_name(format!("{}.vaultvlv", name_of(&path)));
        if path.exists() {
            return Err(AppError::new("taken", ""));
        }
    }
    let lost = safe.with(|vault| backup::export(vault, &path))?.lost;
    let settings = safe.set(|settings| settings.backup = Some(now()))?;
    Ok(Some(Exported { settings, lost }))
}

/// The name of the backup.
#[tauri::command(async)]
pub fn choose_backup(app: AppHandle, waiting: State<Waiting>) -> Result<Option<String>> {
    let Some(path) = choose(&app, "restore.vaultvlv", Some(("Vault vlv", &["vaultvlv"]))) else { return Ok(None) };
    let incoming = backup::Incoming::read(std::fs::File::open(&path)?)?;
    *hold(&waiting.backup) = Some(incoming);
    Ok(Some(name_of(&path)))
}

#[tauri::command(async)]
pub fn open_backup(safe: State<Safe>, waiting: State<Waiting>, secret: Zeroizing<String>) -> Result<backup::Info> {
    let mut waiting = hold(&waiting.backup);
    let incoming = waiting.as_mut().ok_or_else(|| AppError::new("missing", ""))?;
    incoming.open(&secret)?;
    safe.with(|vault| incoming.info(Some(vault.contents()?)))
}

/// Adds what is missing and what is newer.
#[tauri::command(async)]
pub fn merge_backup(safe: State<Safe>, waiting: State<Waiting>) -> Result<backup::Done> {
    let mut waiting = hold(&waiting.backup);
    let incoming = waiting.as_mut().ok_or_else(|| AppError::new("missing", ""))?;
    let done = safe.with(|vault| incoming.merge(vault))?;
    *waiting = None;
    Ok(done)
}

/// Without a vault yet, the backup becomes it.
#[tauri::command(async)]
pub fn adopt_backup(
    app: AppHandle,
    safe: State<Safe>,
    waiting: State<Waiting>,
    secret: Zeroizing<String>,
) -> Result<backup::Done> {
    let mut waiting = hold(&waiting.backup);
    let incoming = waiting.as_mut().ok_or_else(|| AppError::new("missing", ""))?;
    let done = safe.with(|vault| incoming.adopt(vault, &secret))?;
    *waiting = None;
    watch::opened(&app);
    Ok(done)
}

#[tauri::command(async)]
pub fn forget_backup(waiting: State<Waiting>) {
    *hold(&waiting.backup) = None;
}

/// Without the password or the recovery key, the only way on. The files go to the Trash.
#[tauri::command(async)]
pub fn start_over(app: AppHandle, safe: State<Safe>) -> Result<()> {
    for path in vault::paths(&safe.dir) {
        discard(&safe, &path)?;
    }
    safe.forget();
    safe.set(|settings| settings.backup = None)?;
    watch::tell(&app);
    Ok(())
}

/// Says whether a file came.
#[tauri::command(async)]
pub fn add_file(app: AppHandle, safe: State<Safe>, id: String) -> Result<bool> {
    let Some(path) = choose(&app, "attach.txt", None) else { return Ok(false) };
    let bytes = read_up_to(&path, BIGGEST_FILE)?;
    safe.with(|vault| vault.add_file(&id, &name_of(&path), &bytes))?;
    Ok(true)
}

#[tauri::command(async)]
pub fn save_file(app: AppHandle, safe: State<Safe>, id: String, file: String) -> Result<bool> {
    let name = safe.with(|vault| vault.file_name(&id, &file))?;
    let Some(path) = save_as(&app, &name) else { return Ok(false) };
    // Only now: the vault may have closed while the user was choosing.
    let (_, bytes) = safe.with(|vault| vault.file(&id, &file))?;
    write_whole(&path, &bytes)?;
    Ok(true)
}

#[tauri::command(async)]
pub fn remove_file(safe: State<Safe>, id: String, file: String) -> Result<()> {
    safe.with(|vault| vault.remove_file(&id, &file))
}
