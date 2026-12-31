//! What the interface can ask for. It sends ids, never paths, and gets a secret only when the user
//! asks for that one. Passwords are never logged nor put in an error.

use crate::error::{AppError, Result};
use crate::generate::{self, Made, Recipe};
use crate::macos::clipboard;
use crate::model::{Draft, FieldKind, Item, Kind, Place, Report, Secret, Shown, View};
use crate::settings::Settings;
use crate::vault::{Part, State as VaultState, Vault, now};
use crate::{report, watch};
use serde::Deserialize;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;
use zeroize::Zeroizing;

/// The vault is read with the first call, and again after a failure.
pub struct Safe {
    pub dir: PathBuf,
    /// Tests and development. Nothing of the real Mac is touched.
    pub fictional: bool,
    vault: Mutex<Option<Vault>>,
    settings: Mutex<Settings>,
}

impl Safe {
    pub fn new(dir: PathBuf, fictional: bool) -> Self {
        let settings = Mutex::new(Settings::read(&dir));
        Self { dir, fictional, vault: Mutex::default(), settings }
    }

    pub fn with<T>(&self, work: impl FnOnce(&mut Vault) -> Result<T>) -> Result<T> {
        let mut vault = self.vault.lock().unwrap_or_else(PoisonError::into_inner);
        let open = match vault.take() {
            Some(open) => open,
            None => Vault::load(&self.dir)?,
        };
        work(vault.insert(open))
    }

    /// The next call reads it again from the disk.
    pub fn forget(&self) {
        *self.vault.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    pub fn set(&self, work: impl FnOnce(&mut Settings)) -> Result<Settings> {
        let mut settings = self.settings.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = settings.clone();
        work(&mut next);
        next.write(&self.dir)?;
        *settings = next.clone();
        Ok(next)
    }
}

#[tauri::command(async)]
pub fn vault_state(safe: State<Safe>) -> Result<VaultState> {
    safe.with(|vault| Ok(vault.state()))
}

/// Returns the recovery key, only this time.
#[tauri::command(async)]
pub fn create_vault(app: AppHandle, safe: State<Safe>, password: Zeroizing<String>) -> Result<Zeroizing<String>> {
    let recovery = safe.with(|vault| vault.create(&password))?;
    watch::opened(&app);
    Ok(recovery)
}

#[tauri::command(async)]
pub fn unlock(app: AppHandle, safe: State<Safe>, secret: Zeroizing<String>) -> Result<VaultState> {
    let state = safe.with(|vault| {
        vault.unlock(&secret)?;
        Ok(vault.state())
    })?;
    watch::opened(&app);
    Ok(state)
}

#[tauri::command(async)]
pub fn lock_now(app: AppHandle) {
    watch::lock(&app);
}

/// The user is doing something, so the vault stays open.
#[tauri::command(async)]
pub fn touch(safe: State<Safe>) -> Result<()> {
    safe.with(|vault| {
        vault.touch();
        Ok(())
    })
}

/// Without the current password, only after opening with the recovery key. Returns the new recovery key.
#[tauri::command(async)]
pub fn change_password(
    safe: State<Safe>,
    current: Option<Zeroizing<String>>,
    password: Zeroizing<String>,
) -> Result<Zeroizing<String>> {
    safe.with(|vault| vault.change_password(current.as_ref().map(|current| current.as_str()), &password))
}

#[tauri::command(async)]
pub fn view(safe: State<Safe>, place: Place, search: String) -> Result<View> {
    let sort = safe.settings().sort;
    safe.with(|vault| vault.view(&place, &search, sort))
}

#[tauri::command(async)]
pub fn show_item(safe: State<Safe>, id: String) -> Result<Shown> {
    safe.with(|vault| vault.show(&id))
}

#[tauri::command(async)]
pub fn confirm(safe: State<Safe>, id: String, password: Zeroizing<String>) -> Result<()> {
    safe.with(|vault| vault.confirm(&id, &password))
}

#[tauri::command(async)]
pub fn secret(safe: State<Safe>, id: String, part: Part) -> Result<Secret> {
    safe.with(|vault| vault.secret(&id, &part))
}

/// Copies without passing through the interface.
#[tauri::command(async)]
pub fn copy(app: AppHandle, safe: State<Safe>, id: String, part: Part) -> Result<()> {
    let text = safe.with(|vault| vault.secret(&id, &part))?;
    clipboard::copy(&app, text, safe.settings().clear_after);
    Ok(())
}

/// What the generator made, or the recovery key.
#[tauri::command(async)]
pub fn copy_text(app: AppHandle, safe: State<Safe>, text: Zeroizing<String>) {
    clipboard::copy(&app, text, safe.settings().clear_after);
}

/// What is used most of each kind: the password, the number, the text of a note.
pub fn main_part(item: &Item) -> Part {
    let filled = || item.fields.iter().filter(|field| !field.value.is_empty());
    let hidden =
        filled().find(|field| field.name == "password").or_else(|| filled().find(|field| field.kind == FieldKind::Secret));
    match (item.kind, hidden, filled().next()) {
        (Kind::Note, None, _) | (_, None, None) => Part::Notes,
        (_, Some(field), _) | (_, None, Some(field)) => Part::Field(field.id.clone()),
    }
}

#[tauri::command(async)]
pub fn edit_item(safe: State<Safe>, id: String) -> Result<Draft> {
    safe.with(|vault| vault.edit(&id))
}

#[tauri::command(async)]
pub fn save_item(safe: State<Safe>, draft: Draft) -> Result<String> {
    safe.with(|vault| vault.save(draft))
}

/// What is being written, in case the vault closes by itself. `None` when it was saved or discarded.
#[tauri::command(async)]
pub fn keep_draft(safe: State<Safe>, draft: Option<Draft>) -> Result<()> {
    safe.with(|vault| vault.keep_draft(draft.as_ref()))
}

#[tauri::command(async)]
pub fn draft(safe: State<Safe>) -> Result<Option<Draft>> {
    safe.with(|vault| vault.draft())
}

#[tauri::command(async)]
pub fn set_favorite(safe: State<Safe>, ids: Vec<String>, on: bool) -> Result<()> {
    safe.with(|vault| vault.set_favorite(&ids, on))
}

#[tauri::command(async)]
pub fn move_items(safe: State<Safe>, ids: Vec<String>, folder: Option<String>) -> Result<()> {
    safe.with(|vault| vault.move_to(&ids, folder.as_deref()))
}

#[tauri::command(async)]
pub fn delete_items(safe: State<Safe>, ids: Vec<String>) -> Result<()> {
    safe.with(|vault| vault.delete(&ids))
}

#[tauri::command(async)]
pub fn restore_items(safe: State<Safe>, ids: Vec<String>) -> Result<()> {
    safe.with(|vault| vault.restore(&ids))
}

#[tauri::command(async)]
pub fn erase_items(safe: State<Safe>, ids: Vec<String>) -> Result<()> {
    safe.with(|vault| vault.erase(&ids))
}

#[tauri::command(async)]
pub fn save_folder(safe: State<Safe>, id: Option<String>, name: String) -> Result<String> {
    safe.with(|vault| vault.save_folder(id, &name))
}

#[tauri::command(async)]
pub fn delete_folder(safe: State<Safe>, id: String) -> Result<()> {
    safe.with(|vault| vault.delete_folder(&id))
}

#[tauri::command(async)]
pub fn generate(recipe: Recipe) -> Result<Made> {
    generate::generate(&recipe)
}

#[tauri::command(async)]
pub fn strength(password: Zeroizing<String>, hints: Vec<String>) -> u8 {
    let hints: Vec<&str> = hints.iter().map(String::as_str).collect();
    report::strength(&password, &hints)
}

#[tauri::command(async)]
pub fn security_report(safe: State<Safe>) -> Result<Report> {
    safe.with(|vault| report::report(vault, now()))
}

/// The page that a field says, in the browser.
#[tauri::command(async)]
pub fn open_site(app: AppHandle, safe: State<Safe>, id: String, field: String) -> Result<()> {
    let text = safe.with(|vault| vault.secret(&id, &Part::Field(field)))?;
    let address = address(&text).ok_or_else(|| AppError::new("link", ""))?;
    app.opener().open_url(address, None::<&str>).map_err(|error| AppError::new("link", error.to_string()))
}

/// Only web pages. Without `https://`, it is added.
fn address(text: &str) -> Option<String> {
    let text = text.trim();
    let lower = text.to_ascii_lowercase();
    let is_web = lower.starts_with("https://") || lower.starts_with("http://");
    // `javascript:` or `file:` would do something else, but `example.com:8080` is a page.
    let scheme = lower.split_once(':').is_some_and(|(start, rest)| {
        !start.contains('.') && start != "localhost" && !rest.starts_with(|c: char| c.is_ascii_digit())
    });
    if text.is_empty()
        || (!is_web && (scheme || text.starts_with('/')))
        || text.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return None;
    }
    Some(if is_web { text.into() } else { format!("https://{text}") })
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    Project,
    Sourceforge,
    Author,
    License,
}

#[tauri::command]
pub fn open_page(app: AppHandle, page: Page) -> Result<()> {
    let address = match page {
        Page::Project => "https://github.com/VlV-515/vault-vlv",
        Page::Sourceforge => "https://sourceforge.net/projects/vault-vlv/",
        Page::Author => "https://github.com/VlV-515",
        Page::License => "https://github.com/VlV-515/vault-vlv/blob/master/LICENSE",
    };
    app.opener().open_url(address, None::<&str>).map_err(|error| AppError::new("link", error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_pages_open() {
        assert_eq!(address(" example.com/in ").unwrap(), "https://example.com/in");
        assert_eq!(address("http://localhost:80").unwrap(), "http://localhost:80");
        assert_eq!(address("example.com:8080").unwrap(), "https://example.com:8080");
        for wrong in ["", "file:///etc/hosts", "javascript:alert(1)", "/Applications", "x-apple:here", "a b.com", "https://a\nb"]
        {
            assert!(address(wrong).is_none(), "{wrong}");
        }
    }

    #[test]
    fn a_vault_that_failed_opens_later() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("vault.json");
        std::fs::write(&file, "nothing").unwrap();
        let safe = Safe::new(dir.path().into(), true);
        assert_eq!(safe.with(|vault| Ok(vault.state())).unwrap_err().code, "damaged");
        std::fs::remove_file(file).unwrap();
        assert_eq!(safe.with(|vault| Ok(vault.state())).unwrap(), VaultState::New);
        safe.set(|settings| settings.lock_after = 1).unwrap();
        assert_eq!(Safe::new(dir.path().into(), true).settings().lock_after, 1);
    }
}
