//! Backups: one `.vaultvlv` file, with the vault and its attachments as sealed as they are here. It
//! opens with the master password, or the recovery key, of the day when it was made.

use crate::crypt::Key;
use crate::error::{AppError, Result};
use crate::import::{folder_named, print, prints};
use crate::model::{Attachment, Contents, Item, Old};
use crate::vault::{BIGGEST_FILE, OLD_VALUES, Stored, Vault, now, write_whole};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, Write};
use std::path::Path;
use zeroize::Zeroizing;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const VAULT: &str = "vault.json";
/// More than this is not a vault.
const LARGEST: u64 = 1024 * 1024 * 1024;

fn damaged() -> AppError {
    AppError::new("backup", "")
}

fn zip_error(error: zip::result::ZipError) -> AppError {
    match error {
        zip::result::ZipError::Io(error) => error.into(),
        _ => damaged(),
    }
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Info {
    pub total: usize,
    /// Not here yet.
    pub new: usize,
    /// Newer in the backup than here.
    pub newer: usize,
}

/// How many items went, and the attachments that could not be read. One damaged file must not keep
/// the rest from being saved.
#[derive(Debug, Serialize, PartialEq)]
pub struct Done {
    pub count: usize,
    pub lost: Vec<String>,
}

/// Writes the backup and reads it again.
pub fn export(vault: &Vault, path: &Path) -> Result<Done> {
    let contents = vault.contents()?;
    let stored = vault.stored().ok_or_else(|| AppError::new("missing", ""))?;
    let dir = path.parent().ok_or_else(|| AppError::new("missing", ""))?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    let mut zip = ZipWriter::new(&mut file);
    // What is sealed does not get smaller.
    let how = SimpleFileOptions::default().compression_method(CompressionMethod::Stored).large_file(true);
    zip.start_file(VAULT, how).map_err(zip_error)?;
    zip.write_all(&serde_json::to_vec(stored)?)?;
    let (mut saved, mut lost) = (Vec::new(), Vec::new());
    for attachment in contents.items.iter().flat_map(|item| &item.files) {
        let sealed = std::fs::read(vault.file_path(&attachment.id)?).unwrap_or_default();
        if opens(attachment, &sealed).is_err() {
            lost.push(attachment.name.clone());
            continue;
        }
        zip.start_file(format!("files/{}", attachment.id), how).map_err(zip_error)?;
        zip.write_all(&sealed)?;
        saved.push(attachment);
    }
    zip.finish().map_err(zip_error)?;
    file.as_file().sync_all()?;
    file.rewind()?;
    let mut again = Incoming::read(file.reopen()?)?;
    let count = again.stored.contents(vault.key()?)?.items.len();
    for attachment in saved {
        again.file(attachment)?;
    }
    file.persist(path).map_err(|error| error.error)?;
    Ok(Done { count, lost })
}

fn opens(attachment: &Attachment, sealed: &[u8]) -> Result<()> {
    Key::from_text(&attachment.key)?.open(sealed, &attachment.id).map(|_| ())
}

/// A backup that was chosen. It says nothing until its password opens it.
pub struct Incoming {
    zip: ZipArchive<File>,
    stored: Stored,
    contents: Option<Contents>,
}

impl Incoming {
    pub fn read(file: File) -> Result<Self> {
        let mut zip = ZipArchive::new(file).map_err(zip_error)?;
        let stored = Stored::read(&take(&mut zip, VAULT, LARGEST)?)?;
        Ok(Self { zip, stored, contents: None })
    }

    /// The sealed bytes, only if they open.
    fn file(&mut self, attachment: &Attachment) -> Result<Vec<u8>> {
        let sealed = take(&mut self.zip, &format!("files/{}", attachment.id), BIGGEST_FILE + 1024)?;
        opens(attachment, &sealed)?;
        Ok(sealed)
    }

    pub fn open(&mut self, secret: &str) -> Result<()> {
        let (key, _) = self.stored.lock.open(secret)?;
        self.contents = Some(self.stored.contents(&key)?);
        Ok(())
    }

    fn contents(&self) -> Result<&Contents> {
        self.contents.as_ref().ok_or_else(|| AppError::new("locked", ""))
    }

    /// The items to bring: those that are missing, and those that are newer. The rest stays as it is.
    fn plan(&self, own: &Contents) -> Result<(HashSet<String>, HashSet<String>)> {
        let here: HashMap<&str, i64> = own.items.iter().map(|item| (item.id.as_str(), item.updated)).collect();
        let said = prints(own);
        let (mut new, mut newer) = (HashSet::new(), HashSet::new());
        for item in &self.contents()?.items {
            match here.get(item.id.as_str()) {
                Some(updated) if item.updated > *updated => newer.insert(item.id.clone()),
                Some(_) => false,
                // Imported on both sides from the same file, and with nothing else.
                None if item.files.is_empty() && item.old.is_empty() && said.contains(&print(item)) => false,
                None => new.insert(item.id.clone()),
            };
        }
        Ok((new, newer))
    }

    pub fn info(&self, own: Option<&Contents>) -> Result<Info> {
        let empty = Contents::default();
        let (new, newer) = self.plan(own.unwrap_or(&empty))?;
        Ok(Info { total: self.contents()?.items.len(), new: new.len(), newer: newer.len() })
    }

    /// Puts the attachments first. Returns the ones that the backup does not have whole.
    fn bring_files(&mut self, vault: &Vault, ids: Option<&HashSet<String>>) -> Result<Vec<String>> {
        let mut lost = Vec::new();
        let items = self.contents()?.items.iter().filter(|item| ids.is_none_or(|ids| ids.contains(&item.id)));
        let files: Vec<Attachment> = items.flat_map(|item| item.files.clone()).collect();
        for attachment in &files {
            let path = vault.file_path(&attachment.id)?;
            if path.exists() {
                continue;
            }
            match self.file(attachment) {
                Ok(sealed) => write_whole(&path, &sealed)?,
                Err(_) => lost.push(attachment.name.clone()),
            }
        }
        Ok(lost)
    }

    /// In a Mac without a vault: the backup becomes the vault, with the password it had.
    pub fn adopt(&mut self, vault: &mut Vault, secret: &str) -> Result<Done> {
        self.open(secret)?;
        let lost = self.bring_files(vault, None)?;
        vault.adopt(self.stored.clone(), secret)?;
        Ok(Done { count: self.contents()?.items.len(), lost })
    }

    /// Adds what is missing and brings what is newer. It never deletes: what a newer
    /// one replaces stays in its history.
    pub fn merge(&mut self, vault: &mut Vault) -> Result<Done> {
        let (new, newer) = self.plan(vault.contents()?)?;
        let all: HashSet<String> = new.union(&newer).cloned().collect();
        let lost = self.bring_files(vault, Some(&all))?;
        let theirs = self.contents()?;
        vault.change(|own| {
            for item in theirs.items.iter().filter(|item| all.contains(&item.id)) {
                let mut item = item.clone();
                let name = item.folder.as_ref().and_then(|id| theirs.folders.iter().find(|folder| folder.id == *id));
                item.folder = name.map(|folder| folder_named(own, &folder.name));
                if let Some(at) = own.items.iter().position(|one| one.id == item.id) {
                    keep_own(&mut item, own.items.swap_remove(at));
                }
                own.items.push(item);
            }
            Ok(Done { count: all.len(), lost })
        })
    }
}

/// What this Mac had and the newer item does not: attachments, values and notes.
fn keep_own(item: &mut Item, own: Item) {
    let time = now();
    let mut kept = false;
    for file in own.files {
        if !item.files.iter().any(|one| one.id == file.id) {
            item.files.push(file);
            kept = true;
        }
    }
    let mut old = own.old;
    for field in own.fields.iter().filter(|field| !field.value.is_empty()) {
        if !item.fields.iter().any(|one| one.id == field.id && one.value == field.value) {
            old.push(Old::of(field, time));
        }
    }
    if !own.notes.trim().is_empty() && own.notes != item.notes {
        let notes = Zeroizing::new(own.notes.to_string());
        old.push(Old { field: "notes".into(), name: "notes".into(), label: String::new(), value: notes, until: time });
    }
    for one in old {
        // The same change can be in both, with another time.
        if !item.old.iter().any(|other| other.field == one.field && other.value == one.value) {
            item.old.push(one);
            kept = true;
        }
    }
    item.old.sort_by_key(|one| std::cmp::Reverse(one.until));
    item.old.truncate(OLD_VALUES);
    if own.deleted.is_none() && item.deleted.take().is_some() {
        kept = true;
    }
    // Now it says more than the backup, so it is newer than it.
    if kept {
        item.updated = time;
    }
}

fn take(zip: &mut ZipArchive<File>, name: &str, limit: u64) -> Result<Vec<u8>> {
    let file = zip.by_name(name).map_err(zip_error)?;
    let mut bytes = Vec::new();
    // The size that the file declares may be a lie.
    file.take(limit + 1).read_to_end(&mut bytes).map_err(|_| damaged())?;
    if bytes.len() as u64 > limit { Err(damaged()) } else { Ok(bytes) }
}
