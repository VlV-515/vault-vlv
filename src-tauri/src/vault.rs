//! The vault: one sealed file with everything, and one more for each attachment. It is open only
//! between the password and the lock, and nothing leaves it without a reason.
//!
//! Every change is made on a copy, written whole, and only then kept. A failure changes nothing.

use crate::crypt::{Key, Lock};
use crate::error::{AppError, Result};
use crate::model::*;
use crate::report::strength;
use crate::settings::Sort;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

pub const FORMAT: u32 = 1;
const FILE: &str = "vault.json";
const FILES: &str = "files";
const DAY: i64 = 86_400_000;
/// How long the deleted items wait.
const KEPT: i64 = 30 * DAY;
/// How long one confirmation opens a guarded item.
const GRANT: i64 = 2 * 60_000;
pub const OLD_VALUES: usize = 20;
const LONGEST_FIELD: usize = 20_000;
const LONGEST_NOTES: usize = 200_000;
const MOST_FIELDS: usize = 60;
pub const BIGGEST_FILE: u64 = 50 * 1024 * 1024;

#[derive(Clone, Serialize, Deserialize)]
pub struct Stored {
    pub format: u32,
    pub lock: Lock,
    pub data: String,
}

struct Open {
    key: Key,
    contents: Contents,
    /// With the recovery key: the password is gone, so another one can be set without it.
    recovered: bool,
    grants: HashMap<String, i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    New,
    Locked,
    Open,
    /// Open with the recovery key, and waiting for another password.
    Recovered,
}

/// What can be shown or copied from an item.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "id")]
pub enum Part {
    Field(String),
    Notes,
    /// By its place in the list.
    Old(usize),
}

pub struct Vault {
    dir: PathBuf,
    stored: Option<Stored>,
    open: Option<Open>,
    /// What was being written when the vault closed. Sealed.
    draft: Option<Vec<u8>>,
    used: i64,
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis() as i64)
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn missing() -> AppError {
    AppError::new("missing", "")
}

/// Only its owner can read it, and it takes its place when it is whole.
pub fn write_whole(path: &Path, bytes: &[u8]) -> Result<()> {
    let dir = path.parent().ok_or_else(missing)?;
    std::fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|error| error.error)?;
    // The new name should reach the disk too. If not, the file is already in its place.
    let _ = std::fs::File::open(dir).and_then(|dir| dir.sync_all());
    Ok(())
}

/// Lower case and without accents, to search and to sort.
pub fn plain(text: &str) -> String {
    text.nfd().filter(|c| !unicode_normalization::char::is_combining_mark(*c)).flat_map(char::to_lowercase).collect()
}

impl Stored {
    pub fn read(bytes: &[u8]) -> Result<Self> {
        #[derive(Deserialize)]
        struct Format {
            format: u32,
        }
        let damaged = |_| AppError::new("damaged", "");
        // A later version may have changed anything but this.
        let Format { format } = serde_json::from_slice(bytes).map_err(damaged)?;
        if format > FORMAT {
            return Err(AppError::new("newer", ""));
        }
        serde_json::from_slice(bytes).map_err(damaged)
    }

    pub fn seal(lock: Lock, key: &Key, contents: &Contents) -> Result<Self> {
        let plain = Zeroizing::new(serde_json::to_vec(contents)?);
        Ok(Self { format: FORMAT, lock, data: STANDARD.encode(key.seal(&plain, "vault")?) })
    }

    pub fn contents(&self, key: &Key) -> Result<Contents> {
        let damaged = || AppError::new("damaged", "");
        let sealed = STANDARD.decode(&self.data).map_err(|_| damaged())?;
        serde_json::from_slice(&key.open(&sealed, "vault")?).map_err(|_| damaged())
    }
}

impl Vault {
    pub fn load(dir: &Path) -> Result<Self> {
        let stored = match std::fs::read(dir.join(FILE)) {
            Ok(bytes) => Some(Stored::read(&bytes)?),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        Ok(Self { dir: dir.into(), stored, open: None, draft: None, used: now() })
    }

    pub fn state(&self) -> State {
        match (&self.stored, &self.open) {
            (None, _) => State::New,
            (_, None) => State::Locked,
            (_, Some(open)) if open.recovered => State::Recovered,
            _ => State::Open,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    fn opened(&self) -> Result<&Open> {
        self.open.as_ref().ok_or_else(|| AppError::new("locked", ""))
    }

    pub fn contents(&self) -> Result<&Contents> {
        Ok(&self.opened()?.contents)
    }

    pub fn key(&self) -> Result<&Key> {
        Ok(&self.opened()?.key)
    }

    pub fn stored(&self) -> Option<&Stored> {
        self.stored.as_ref()
    }

    pub fn file_path(&self, id: &str) -> Result<PathBuf> {
        // A backup made by someone else must not choose a path.
        uuid::Uuid::parse_str(id).map_err(|_| AppError::new("damaged", ""))?;
        Ok(self.dir.join(FILES).join(id))
    }

    fn write(&self, stored: &Stored) -> Result<()> {
        write_whole(&self.dir.join(FILE), &serde_json::to_vec(stored)?)
    }

    /// Returns the recovery key, to show it once.
    pub fn create(&mut self, password: &str) -> Result<Zeroizing<String>> {
        if self.stored.is_some() {
            return Err(AppError::new("exists", ""));
        }
        self.start(password, Contents::default())
    }

    /// A new key, sealed with a new password.
    fn start(&mut self, password: &str, contents: Contents) -> Result<Zeroizing<String>> {
        let (lock, key, recovery) = Lock::new(password)?;
        let stored = Stored::seal(lock, &key, &contents)?;
        let draft = self.draft().ok().flatten();
        self.write(&stored)?;
        self.stored = Some(stored);
        self.open = Some(Open { key, contents, recovered: false, grants: HashMap::new() });
        self.used = now();
        // It was sealed with the previous key.
        self.keep_draft(draft.as_ref())?;
        Ok(Zeroizing::new(recovery))
    }

    pub fn unlock(&mut self, secret: &str) -> Result<()> {
        let stored = self.stored.as_ref().ok_or_else(missing)?;
        let (key, recovered) = stored.lock.open(secret)?;
        let contents = stored.contents(&key)?;
        self.open = Some(Open { key, contents, recovered, grants: HashMap::new() });
        self.used = now();
        // Nothing here is a reason to keep the user out.
        let _ = self.purge(now());
        let _ = self.sweep();
        Ok(())
    }

    /// Takes the place of a vault that does not exist yet.
    pub fn adopt(&mut self, stored: Stored, secret: &str) -> Result<()> {
        if self.stored.is_some() {
            return Err(AppError::new("exists", ""));
        }
        self.write(&stored)?;
        self.stored = Some(stored);
        self.unlock(secret)
    }

    pub fn lock(&mut self) {
        self.open = None;
    }

    /// Says whether it closed now.
    pub fn lock_if_idle(&mut self, minutes: u32, now: i64) -> bool {
        // With a clock set back there is no way to know, so it closes.
        let idle = !(0..i64::from(minutes) * 60_000).contains(&(now - self.used));
        let close = self.open.is_some() && minutes > 0 && idle;
        if close {
            self.lock();
        }
        close
    }

    pub fn touch(&mut self) {
        self.used = now();
    }

    pub fn check(&self, password: &str) -> Result<()> {
        self.stored.as_ref().ok_or_else(missing)?.lock.check(password)
    }

    /// Everything is sealed again with another key, so old copies do not open the new vault. The
    /// recovery key changes too. The current password is not needed after using the recovery key.
    pub fn change_password(&mut self, current: Option<&str>, password: &str) -> Result<Zeroizing<String>> {
        let open = self.opened()?;
        match current {
            Some(current) => self.check(current)?,
            None if open.recovered => {}
            None => return Err(AppError::new("password", "")),
        }
        let contents = open.contents.clone();
        self.start(password, contents)
    }

    /// Changes a copy, writes it, and keeps it only if it could be written.
    pub fn change<T>(&mut self, work: impl FnOnce(&mut Contents) -> Result<T>) -> Result<T> {
        let open = self.opened()?;
        let lock = self.stored.as_ref().ok_or_else(missing)?.lock.clone();
        let mut contents = open.contents.clone();
        let result = work(&mut contents)?;
        let stored = Stored::seal(lock, &open.key, &contents)?;
        self.write(&stored)?;
        self.stored = Some(stored);
        if let Some(open) = &mut self.open {
            open.contents = contents;
        }
        self.used = now();
        Ok(result)
    }

    pub fn item(&self, id: &str) -> Result<&Item> {
        self.contents()?.items.iter().find(|item| item.id == id).ok_or_else(missing)
    }

    pub fn view(&self, place: &Place, search: &str, sort: Sort) -> Result<View> {
        let contents = self.contents()?;
        let words: Vec<String> = plain(search).split_whitespace().map(String::from).collect();
        let mut counts = BTreeMap::new();
        let mut count = |name: String| *counts.entry(name).or_insert(0) += 1;
        for item in &contents.items {
            if item.deleted.is_some() {
                count("deleted".into());
                continue;
            }
            count("all".into());
            count(kind_name(item.kind));
            if item.favorite {
                count("favorites".into());
            }
            if let Some(folder) = &item.folder {
                count(folder.clone());
            }
        }
        let mut rows: Vec<Row> =
            contents.items.iter().filter(|item| is_in(item, place) && says(item, &words)).map(Item::row).collect();
        match sort {
            Sort::Title => rows.sort_by_cached_key(|row| (plain(&row.title), row.subtitle.clone())),
            Sort::Updated => rows.sort_by_key(|row| -row.updated),
        }
        let mut folders = contents.folders.clone();
        folders.sort_by_cached_key(|folder| plain(&folder.name));
        Ok(View { rows, folders, counts })
    }

    pub fn show(&self, id: &str) -> Result<Shown> {
        let item = self.item(id)?;
        let same = |other: &&Item| other.id != item.id && other.deleted.is_none() && other.password() == item.password();
        Ok(Shown {
            row: item.row(),
            fields: item
                .fields
                .iter()
                .map(|field| ShownField {
                    id: field.id.clone(),
                    name: field.name.clone(),
                    label: field.label.clone(),
                    kind: field.kind,
                    value: (field.kind != FieldKind::Secret).then(|| field.value.clone()),
                })
                .collect(),
            notes: (!item.guarded).then(|| item.notes.clone()),
            created: item.created,
            renewed: item.renewed,
            old: item
                .old
                .iter()
                .map(|old| ShownOld {
                    name: old.name.clone(),
                    label: old.label.clone(),
                    field: old.field.clone(),
                    until: old.until,
                })
                .collect(),
            files: item
                .files
                .iter()
                .map(|file| ShownFile { id: file.id.clone(), name: file.name.clone(), size: file.size })
                .collect(),
            strength: item.password().map(|password| strength(password, &hints(item))),
            reused: if item.password().is_some() { self.contents()?.items.iter().filter(same).count() } else { 0 },
        })
    }

    /// The master password again, for one guarded item and a short time.
    pub fn confirm(&mut self, id: &str, password: &str) -> Result<()> {
        self.item(id)?;
        self.check(password)?;
        if let Some(open) = &mut self.open {
            open.grants.insert(id.into(), now());
        }
        self.used = now();
        Ok(())
    }

    /// The only way to what a guarded item hides.
    fn allowed(&self, id: &str) -> Result<&Item> {
        let item = self.item(id)?;
        let granted = self.opened()?.grants.get(id).is_some_and(|since| (0..GRANT).contains(&(now() - since)));
        if item.guarded && !granted { Err(AppError::new("confirm", "")) } else { Ok(item) }
    }

    pub fn secret(&self, id: &str, part: &Part) -> Result<Secret> {
        if let Part::Field(field) = part {
            let item = self.item(id)?;
            let field = item.fields.iter().find(|one| one.id == *field).ok_or_else(missing)?;
            return if field.kind == FieldKind::Secret {
                self.allowed(id).map(|_| field.value.clone())
            } else {
                Ok(field.value.clone())
            };
        }
        let item = self.allowed(id)?;
        match part {
            Part::Old(at) => item.old.get(*at).map(|old| old.value.clone()).ok_or_else(missing),
            _ => Ok(item.notes.clone()),
        }
    }

    /// Everything, to edit it.
    pub fn edit(&self, id: &str) -> Result<Draft> {
        let item = self.allowed(id)?;
        if item.deleted.is_some() {
            return Err(AppError::new("deleted", ""));
        }
        Ok(Draft {
            id: Some(item.id.clone()),
            kind: item.kind,
            title: item.title.clone(),
            folder: item.folder.clone(),
            favorite: item.favorite,
            guarded: item.guarded,
            fields: item.fields.clone(),
            notes: item.notes.clone(),
        })
    }

    pub fn save(&mut self, draft: Draft) -> Result<String> {
        let title = draft.title.trim().to_owned();
        if title.is_empty() || title.chars().count() > 200 {
            return Err(AppError::new("title", ""));
        }
        let too_long = |field: &Field| field.value.len() > LONGEST_FIELD || field.label.len() > 400 || field.name.len() > 40;
        if draft.fields.len() > MOST_FIELDS || draft.fields.iter().any(too_long) || draft.notes.len() > LONGEST_NOTES {
            return Err(AppError::new("long", ""));
        }
        if let Some(id) = &draft.id
            && self.allowed(id)?.deleted.is_some()
        {
            return Err(AppError::new("deleted", ""));
        }
        let time = now();
        let id = self.change(|contents| {
            let mut fields = draft.fields;
            let mut seen = HashSet::new();
            for field in &mut fields {
                if field.id.is_empty() || !seen.insert(field.id.clone()) {
                    field.id = new_id();
                }
            }
            let folder = draft.folder.filter(|id| contents.folders.iter().any(|folder| folder.id == *id));
            let Some(id) = draft.id else {
                let id = new_id();
                contents.items.push(Item {
                    id: id.clone(),
                    kind: draft.kind,
                    title,
                    folder,
                    favorite: draft.favorite,
                    guarded: draft.guarded,
                    fields,
                    notes: draft.notes,
                    created: time,
                    updated: time,
                    renewed: time,
                    deleted: None,
                    old: Vec::new(),
                    files: Vec::new(),
                });
                return Ok(id);
            };
            let item = contents.items.iter_mut().find(|item| item.id == id).ok_or_else(missing)?;
            for before in item.fields.iter().filter(|field| field.kind == FieldKind::Secret && !field.value.is_empty()) {
                // Also when it was emptied or taken away.
                if !fields.iter().any(|field| field.id == before.id && field.value == before.value) {
                    item.old.insert(0, Old::of(before, time));
                }
            }
            item.old.truncate(OLD_VALUES);
            if item.password() != fields.iter().find(|field| field.name == "password").map(|field| field.value.as_str()) {
                item.renewed = time;
            }
            (item.title, item.folder, item.fields, item.notes) = (title, folder, fields, draft.notes);
            (item.favorite, item.guarded, item.updated) = (draft.favorite, draft.guarded, time);
            Ok(id)
        })?;
        self.draft = None;
        Ok(id)
    }

    fn each(&mut self, ids: &[String], work: impl Fn(&mut Item)) -> Result<()> {
        self.change(|contents| {
            contents.items.iter_mut().filter(|item| ids.contains(&item.id)).for_each(work);
            Ok(())
        })
    }

    pub fn set_favorite(&mut self, ids: &[String], on: bool) -> Result<()> {
        self.each(ids, |item| item.favorite = on)
    }

    pub fn move_to(&mut self, ids: &[String], folder: Option<&str>) -> Result<()> {
        if folder.is_some_and(|id| self.contents().is_ok_and(|contents| contents.folders.iter().all(|one| one.id != id))) {
            return Err(missing());
        }
        self.each(ids, |item| item.folder = folder.map(String::from))
    }

    pub fn delete(&mut self, ids: &[String]) -> Result<()> {
        let time = now();
        self.each(ids, |item| item.deleted = item.deleted.or(Some(time)))
    }

    pub fn restore(&mut self, ids: &[String]) -> Result<()> {
        self.each(ids, |item| item.deleted = None)
    }

    /// For good, and only what was deleted before.
    pub fn erase(&mut self, ids: &[String]) -> Result<()> {
        self.change(|contents| {
            contents.items.retain(|item| item.deleted.is_none() || !ids.contains(&item.id));
            Ok(())
        })?;
        self.sweep()
    }

    fn purge(&mut self, now: i64) -> Result<()> {
        let late = |item: &Item| item.deleted.is_some_and(|since| now - since > KEPT);
        let ids: Vec<String> = self.contents()?.items.iter().filter(|item| late(item)).map(|item| item.id.clone()).collect();
        if ids.is_empty() { Ok(()) } else { self.erase(&ids) }
    }

    /// Removes the sealed files that no item has.
    fn sweep(&self) -> Result<()> {
        let known: HashSet<&str> =
            self.contents()?.items.iter().flat_map(|item| &item.files).map(|file| file.id.as_str()).collect();
        let Ok(entries) = std::fs::read_dir(self.dir.join(FILES)) else { return Ok(()) };
        for entry in entries.flatten() {
            if !known.contains(entry.file_name().to_string_lossy().as_ref()) {
                std::fs::remove_file(entry.path())?;
            }
        }
        Ok(())
    }

    pub fn save_folder(&mut self, id: Option<String>, name: &str) -> Result<String> {
        let name = name.trim().to_owned();
        if name.is_empty() || name.chars().count() > 80 {
            return Err(AppError::new("name", ""));
        }
        self.change(|contents| {
            let same = contents.folders.iter().find(|folder| plain(&folder.name) == plain(&name));
            if same.is_some_and(|same| Some(&same.id) != id.as_ref()) {
                return Err(AppError::new("same_name", ""));
            }
            let Some(id) = id else {
                let id = new_id();
                contents.folders.push(Folder { id: id.clone(), name });
                return Ok(id);
            };
            contents.folders.iter_mut().find(|folder| folder.id == id).ok_or_else(missing)?.name = name;
            Ok(id)
        })
    }

    /// Its items stay, without a folder.
    pub fn delete_folder(&mut self, id: &str) -> Result<()> {
        self.change(|contents| {
            contents.folders.retain(|folder| folder.id != id);
            contents.items.iter_mut().filter(|item| item.folder.as_deref() == Some(id)).for_each(|item| item.folder = None);
            Ok(())
        })
    }

    pub fn add_file(&mut self, item: &str, name: &str, bytes: &[u8]) -> Result<()> {
        if bytes.len() as u64 > BIGGEST_FILE {
            return Err(AppError::new("big", ""));
        }
        if self.item(item)?.deleted.is_some() {
            return Err(AppError::new("deleted", ""));
        }
        let (id, key) = (new_id(), Key::new()?);
        let path = self.file_path(&id)?;
        write_whole(&path, &key.seal(bytes, &id)?)?;
        let file = Attachment { id, name: name.chars().take(200).collect(), size: bytes.len() as u64, key: key.to_text() };
        let added = self.change(|contents| {
            let item = contents.items.iter_mut().find(|one| one.id == item).ok_or_else(missing)?;
            item.files.push(file);
            item.updated = now();
            Ok(())
        });
        if added.is_err() {
            let _ = std::fs::remove_file(path);
        }
        added
    }

    /// Its name, before choosing where it goes.
    pub fn file_name(&self, item: &str, file: &str) -> Result<String> {
        self.allowed(item)?.files.iter().find(|one| one.id == file).map(|file| file.name.clone()).ok_or_else(missing)
    }

    /// Its name and what it holds.
    pub fn file(&self, item: &str, file: &str) -> Result<(String, Zeroizing<Vec<u8>>)> {
        let file = self.allowed(item)?.files.iter().find(|one| one.id == file).ok_or_else(missing)?;
        let sealed = std::fs::read(self.file_path(&file.id)?)?;
        Ok((file.name.clone(), Key::from_text(&file.key)?.open(&sealed, &file.id)?))
    }

    pub fn remove_file(&mut self, item: &str, file: &str) -> Result<()> {
        self.allowed(item)?;
        self.change(|contents| {
            let item = contents.items.iter_mut().find(|one| one.id == item).ok_or_else(missing)?;
            item.files.retain(|one| one.id != file);
            item.updated = now();
            Ok(())
        })?;
        self.sweep()
    }

    /// What is being written stays here, sealed, in case the vault closes by itself.
    pub fn keep_draft(&mut self, draft: Option<&Draft>) -> Result<()> {
        self.draft = match draft {
            Some(draft) => Some(self.key()?.seal(&Zeroizing::new(serde_json::to_vec(draft)?), "draft")?),
            None => None,
        };
        Ok(())
    }

    pub fn draft(&self) -> Result<Option<Draft>> {
        let Some(sealed) = &self.draft else { return Ok(None) };
        let draft = self.key()?.open(sealed, "draft")?;
        Ok(serde_json::from_slice(&draft).ok())
    }
}

/// Every file of the vault, to start over. It may be too damaged to open.
pub fn paths(dir: &Path) -> Vec<PathBuf> {
    [FILE, FILES].iter().map(|name| dir.join(name)).filter(|path| path.exists()).collect()
}

/// What a guesser would try first with this item.
pub fn hints(item: &Item) -> Vec<&str> {
    let shown = item.fields.iter().filter(|field| field.kind != FieldKind::Secret).map(|field| field.value.as_str());
    std::iter::once(item.title.as_str()).chain(shown).collect()
}

fn kind_name(kind: Kind) -> String {
    serde_json::to_value(kind).ok().and_then(|name| name.as_str().map(String::from)).unwrap_or_default()
}

fn is_in(item: &Item, place: &Place) -> bool {
    match place {
        Place::Deleted => return item.deleted.is_some(),
        _ if item.deleted.is_some() => return false,
        Place::All => {}
        Place::Favorites => return item.favorite,
        Place::Kind(kind) => return item.kind == *kind,
        Place::Folder(id) => return item.folder.as_ref() == Some(id),
    }
    true
}

/// Searches in what can be seen, never in what is hidden.
fn says(item: &Item, words: &[String]) -> bool {
    if words.is_empty() {
        return true;
    }
    let mut text = Zeroizing::new(plain(&item.title));
    for field in item.fields.iter().filter(|field| field.kind != FieldKind::Secret) {
        text.push('\n');
        text.push_str(&plain(&field.value));
    }
    if !item.guarded {
        text.push('\n');
        text.push_str(&plain(&item.notes));
    }
    words.iter().all(|word| text.contains(word.as_str()))
}

#[cfg(test)]
#[path = "vault_tests.rs"]
mod tests;
