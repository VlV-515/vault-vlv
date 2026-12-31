use super::*;
use crate::backup::{self, Incoming};
use crate::report::report;

const PASSWORD: &str = "fictional one";

struct Place {
    dir: tempfile::TempDir,
    vault: Vault,
    recovery: String,
}

fn place() -> Place {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = Vault::load(dir.path()).unwrap();
    assert_eq!(vault.state(), State::New);
    let recovery = vault.create(PASSWORD).unwrap().to_string();
    Place { dir, vault, recovery }
}

fn field(name: &str, kind: FieldKind, value: &str) -> Field {
    Field { id: String::new(), name: name.into(), label: String::new(), kind, value: Zeroizing::new(value.into()) }
}

fn login(title: &str, password: &str) -> Draft {
    Draft {
        id: None,
        kind: Kind::Login,
        title: title.into(),
        folder: None,
        favorite: false,
        guarded: false,
        fields: vec![
            field("username", FieldKind::Text, "ana@example.com"),
            field("password", FieldKind::Secret, password),
            field("website", FieldKind::Url, "mail.example.com"),
        ],
        notes: Zeroizing::new("canción secreta".into()),
    }
}

fn titles(vault: &Vault, place: Place2, search: &str) -> Vec<String> {
    vault.view(&place, search, Sort::Title).unwrap().rows.into_iter().map(|row| row.title).collect()
}
use crate::model::Place as Place2;

/// Every byte that is on the disk.
fn on_disk(dir: &Path) -> Vec<u8> {
    let mut all = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        if entry.path().is_dir() {
            all.extend(on_disk(&entry.path()))
        } else {
            all.extend(std::fs::read(entry.path()).unwrap())
        }
        all.extend(entry.file_name().as_encoded_bytes());
    }
    all
}

#[test]
fn nothing_can_be_read_without_the_password() {
    use std::os::unix::fs::PermissionsExt;
    let Place { dir, mut vault, recovery } = place();
    vault.save_folder(None, "Hogar").unwrap();
    let id = vault.save(login("Luna Mail", "Marea-Cobre-71")).unwrap();
    vault.add_file(&id, "contrato.txt", b"texto del contrato").unwrap();
    let disk = on_disk(dir.path());
    let recovery_plain = recovery.replace('-', "");
    for word in ["Luna", "ana@", "Marea", "example", "Hogar", "canci", "contrato", PASSWORD, &recovery, &recovery_plain] {
        assert!(!disk.windows(word.len()).any(|part| part == word.as_bytes()), "{word}");
    }
    let mode = std::fs::metadata(dir.path().join(FILE)).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);

    vault.lock();
    assert_eq!(vault.state(), State::Locked);
    assert_eq!(vault.show(&id).err().unwrap().code, "locked");
    assert_eq!(vault.save(login("x", "x")).unwrap_err().code, "locked");
    let mut again = Vault::load(dir.path()).unwrap();
    assert_eq!(again.unlock("fictional two").unwrap_err().code, "password");
    again.unlock(PASSWORD).unwrap();
    assert_eq!(titles(&again, Place2::All, ""), ["Luna Mail"]);
    assert_eq!(again.create(PASSWORD).unwrap_err().code, "exists");
}

#[test]
fn a_new_password_leaves_the_old_ones_outside() {
    let Place { dir, mut vault, recovery } = place();
    vault.save(login("Luna", "Marea-Cobre-71")).unwrap();
    let before = std::fs::read(dir.path().join(FILE)).unwrap();
    assert_eq!(vault.change_password(Some("wrong one here"), "fictional new").unwrap_err().code, "password");
    assert_eq!(vault.change_password(None, "fictional new").unwrap_err().code, "password");
    let next = vault.change_password(Some(PASSWORD), "fictional new").unwrap();
    // The key inside an old copy does not open the new file.
    let old = Stored::read(&before).unwrap();
    let (key, _) = old.lock.open(PASSWORD).unwrap();
    assert!(Stored::read(&std::fs::read(dir.path().join(FILE)).unwrap()).unwrap().contents(&key).is_err());
    vault.lock();
    assert!(vault.unlock(PASSWORD).is_err() && vault.unlock(&recovery).is_err());
    vault.unlock(&next).unwrap();
    assert_eq!(vault.state(), State::Recovered);
    vault.change_password(None, "fictional three").unwrap();
    assert_eq!(vault.state(), State::Open);
    vault.lock();
    vault.unlock("fictional three").unwrap();
    assert_eq!(titles(&vault, Place2::All, "").len(), 1);
}

#[test]
fn what_a_guarded_item_hides_needs_the_password() {
    let Place { mut vault, .. } = place();
    let id = vault.save(Draft { guarded: true, ..login("Luna", "Marea-Cobre-71") }).unwrap();
    let shown = vault.show(&id).unwrap();
    let password = shown.fields.iter().find(|field| field.name == "password").unwrap();
    assert!(password.value.is_none() && shown.notes.is_none());
    let user = shown.fields[0].id.clone();
    assert_eq!(vault.secret(&id, &Part::Field(user)).unwrap().as_str(), "ana@example.com");
    let part = Part::Field(password.id.clone());
    for error in [vault.secret(&id, &part).err(), vault.secret(&id, &Part::Notes).err(), vault.edit(&id).err()] {
        assert_eq!(error.unwrap().code, "confirm");
    }
    assert_eq!(vault.save(Draft { id: Some(id.clone()), ..login("Luna", "other") }).unwrap_err().code, "confirm");
    assert!(titles(&vault, Place2::All, "secreta").is_empty());
    assert_eq!(vault.confirm(&id, "fictional two").unwrap_err().code, "password");
    vault.confirm(&id, PASSWORD).unwrap();
    assert_eq!(vault.secret(&id, &part).unwrap().as_str(), "Marea-Cobre-71");
    vault.lock();
    vault.unlock(PASSWORD).unwrap();
    assert!(vault.secret(&id, &part).is_err());
}

#[test]
fn a_changed_password_stays_in_the_history() {
    let Place { mut vault, .. } = place();
    let id = vault.save(login("Luna", "Marea-Cobre-71")).unwrap();
    let mut draft = vault.edit(&id).unwrap();
    draft.notes = Zeroizing::new("only the notes".into());
    vault.save(draft).unwrap();
    assert!(vault.show(&id).unwrap().old.is_empty());
    for n in 0..OLD_VALUES + 3 {
        let mut draft = vault.edit(&id).unwrap();
        draft.fields[1].value = Zeroizing::new(format!("password {n}"));
        vault.save(draft).unwrap();
    }
    assert_eq!(vault.show(&id).unwrap().old.len(), OLD_VALUES);
    assert_eq!(vault.secret(&id, &Part::Old(0)).unwrap().as_str(), format!("password {}", OLD_VALUES + 1));
    // Emptied or taken away, it stays too.
    let mut draft = vault.edit(&id).unwrap();
    let last = draft.fields.remove(1).value;
    vault.save(draft).unwrap();
    assert_eq!(*vault.secret(&id, &Part::Old(0)).unwrap(), *last);
    assert_eq!(vault.show(&id).unwrap().old[0].name, "password");
    assert_eq!(vault.secret(&id, &Part::Old(99)).unwrap_err().code, "missing");
}

#[test]
fn places_search_and_counts() {
    let Place { mut vault, .. } = place();
    let home = vault.save_folder(None, " Hogar ").unwrap();
    assert_eq!(vault.save_folder(None, "hogár").unwrap_err().code, "same_name");
    let a = vault.save(Draft { folder: Some(home.clone()), favorite: true, ..login("Río", "x") }).unwrap();
    let b = vault.save(login("Álamo", "y")).unwrap();
    vault.save(Draft { kind: Kind::Note, fields: vec![], ..login("Zeta", "") }).unwrap();
    assert_eq!(titles(&vault, Place2::All, ""), ["Álamo", "Río", "Zeta"]);
    assert_eq!(titles(&vault, Place2::Favorites, ""), ["Río"]);
    assert_eq!(titles(&vault, Place2::Kind(Kind::Note), ""), ["Zeta"]);
    assert_eq!(titles(&vault, Place2::Folder(home.clone()), ""), ["Río"]);
    assert_eq!(titles(&vault, Place2::All, "RIO cancion"), ["Río"]);
    // A hidden value cannot be guessed by searching.
    vault.save(login("Other", "Pradera")).unwrap();
    assert!(titles(&vault, Place2::All, "pradera").is_empty());

    vault.delete(&[a.clone(), b.clone()]).unwrap();
    let view = vault.view(&Place2::Deleted, "", Sort::Title).unwrap();
    assert_eq!((view.rows.len(), view.counts["deleted"], view.counts["all"]), (2, 2, 2));
    assert_eq!(vault.edit(&a).err().unwrap().code, "deleted");
    vault.restore(std::slice::from_ref(&a)).unwrap();
    vault.erase(&[a.clone(), b.clone()]).unwrap();
    assert!(vault.item(&a).is_ok() && vault.item(&b).is_err());
    vault.delete_folder(&home).unwrap();
    assert_eq!(vault.item(&a).unwrap().folder, None);
    assert!(vault.move_to(&[a], Some("nothing")).is_err());
}

#[test]
fn deleted_items_leave_after_30_days_with_their_files() {
    let Place { dir, mut vault, .. } = place();
    let id = vault.save(login("Luna", "x")).unwrap();
    vault.add_file(&id, "a.txt", b"text").unwrap();
    vault.delete(std::slice::from_ref(&id)).unwrap();
    let files = || std::fs::read_dir(dir.path().join(FILES)).unwrap().count();
    vault.purge(now() + 29 * DAY).unwrap();
    assert!(vault.item(&id).is_ok() && files() == 1);
    vault.purge(now() + 31 * DAY).unwrap();
    assert!(vault.item(&id).is_err() && files() == 0);
}

#[test]
fn attachments_come_back_as_they_were() {
    let Place { dir, mut vault, .. } = place();
    let id = vault.save(login("Luna", "x")).unwrap();
    vault.add_file(&id, "a.txt", b"fictional text").unwrap();
    let file = vault.show(&id).unwrap().files.remove(0);
    assert_eq!((file.name.as_str(), file.size), ("a.txt", 14));
    assert_eq!(vault.file(&id, &file.id).unwrap().1.as_slice(), b"fictional text");
    vault.change_password(Some(PASSWORD), "fictional new").unwrap();
    assert_eq!(vault.file(&id, &file.id).unwrap().1.as_slice(), b"fictional text");
    let path = dir.path().join(FILES).join(&file.id);
    let mut bytes = std::fs::read(&path).unwrap();
    bytes[30] ^= 1;
    std::fs::write(&path, bytes).unwrap();
    assert_eq!(vault.file(&id, &file.id).unwrap_err().code, "damaged");
    vault.remove_file(&id, &file.id).unwrap();
    assert!(!path.exists());
    assert_eq!(vault.file_path("../vault.json").unwrap_err().code, "damaged");
    assert_eq!(vault.add_file(&id, "b", &vec![0; BIGGEST_FILE as usize + 1]).unwrap_err().code, "big");
}

#[test]
fn a_failed_write_changes_nothing() {
    use std::os::unix::fs::PermissionsExt;
    let Place { dir, mut vault, .. } = place();
    vault.save(login("Luna", "x")).unwrap();
    let set = |mode| std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(mode)).unwrap();
    set(0o500);
    assert_eq!(vault.save(login("Sol", "x")).unwrap_err().code, "store");
    assert_eq!(titles(&vault, Place2::All, ""), ["Luna"]);
    set(0o700);
    vault.save(login("Sol", "x")).unwrap();
    assert_eq!(titles(&vault, Place2::All, ""), ["Luna", "Sol"]);
}

#[test]
fn it_closes_when_nobody_uses_it() {
    let Place { mut vault, .. } = place();
    let start = now();
    vault.keep_draft(Some(&login("Half", "written"))).unwrap();
    assert!(!vault.lock_if_idle(5, start + 4 * 60_000) && !vault.lock_if_idle(0, start + 99 * DAY));
    assert!(vault.lock_if_idle(5, start + 6 * 60_000) && !vault.is_open());
    assert!(!vault.lock_if_idle(5, start + 7 * 60_000));
    vault.unlock(PASSWORD).unwrap();
    // What was being written is still there.
    assert_eq!(vault.draft().unwrap().unwrap().title, "Half");
    vault.keep_draft(None).unwrap();
    assert!(vault.draft().unwrap().is_none());
    assert!(vault.lock_if_idle(5, start - DAY));
}

#[test]
fn wrong_drafts_are_refused() {
    let Place { mut vault, .. } = place();
    let error = |draft, vault: &mut Vault| vault.save(draft).unwrap_err().code;
    assert_eq!(error(login("  ", "x"), &mut vault), "title");
    assert_eq!(error(login("a", &"x".repeat(LONGEST_FIELD + 1)), &mut vault), "long");
    assert_eq!(error(Draft { id: Some(new_id()), ..login("a", "x") }, &mut vault), "missing");
    let id = vault.save(Draft { folder: Some("nothing".into()), ..login("a", "x") }).unwrap();
    assert_eq!(vault.item(&id).unwrap().folder, None);
    let mut ids: Vec<_> = vault.item(&id).unwrap().fields.iter().map(|field| field.id.clone()).collect();
    ids.dedup();
    assert!(ids.len() == 3 && ids.iter().all(|id| !id.is_empty()));
}

#[test]
fn damaged_and_newer_files_are_told_apart() {
    let Place { dir, vault, .. } = place();
    drop(vault);
    let path = dir.path().join(FILE);
    let text = std::fs::read_to_string(&path).unwrap();
    let load = |text: &str| {
        std::fs::write(&path, text).unwrap();
        Vault::load(dir.path())
    };
    assert_eq!(load("{\"format\":2}").err().unwrap().code, "newer");
    assert_eq!(load(&text[..text.len() / 2]).err().unwrap().code, "damaged");
    let at = text.find("\"data\":\"").unwrap() + 60;
    let letter = if &text[at..=at] == "A" { "B" } else { "A" };
    let mut changed = load(&format!("{}{letter}{}", &text[..at], &text[at + 1..])).unwrap();
    assert_eq!(changed.unlock(PASSWORD).unwrap_err().code, "damaged");
    assert!(load(&text).unwrap().unlock(PASSWORD).is_ok());
}

#[test]
fn a_backup_opens_in_another_mac() {
    let Place { dir, mut vault, recovery } = place();
    let folder = vault.save_folder(None, "Hogar").unwrap();
    let id = vault.save(Draft { folder: Some(folder), ..login("Luna", "Marea-Cobre-71") }).unwrap();
    vault.add_file(&id, "a.txt", b"fictional text").unwrap();
    let path = dir.path().join("copy.vaultvlv");
    assert_eq!(backup::export(&vault, &path).unwrap(), backup::Done { count: 1, lost: vec![] });
    let read = || Incoming::read(std::fs::File::open(&path).unwrap()).unwrap();
    assert!(!String::from_utf8_lossy(&std::fs::read(&path).unwrap()).contains("Luna"));

    for secret in [PASSWORD, &recovery] {
        let other = tempfile::tempdir().unwrap();
        let mut mac = Vault::load(other.path()).unwrap();
        assert_eq!(read().adopt(&mut mac, "fictional two").unwrap_err().code, "password");
        assert_eq!(mac.state(), State::New);
        assert_eq!(read().adopt(&mut mac, secret).unwrap().count, 1);
        let file = mac.show(&id).unwrap().files.remove(0);
        assert_eq!(mac.file(&id, &file.id).unwrap().1.as_slice(), b"fictional text");
        assert_eq!(read().adopt(&mut mac, secret).unwrap_err().code, "exists");
    }
    std::fs::write(&path, b"not a backup").unwrap();
    assert_eq!(Incoming::read(std::fs::File::open(&path).unwrap()).err().unwrap().code, "backup");
}

#[test]
fn a_backup_adds_without_deleting() {
    let Place { dir, mut vault, .. } = place();
    let folder = vault.save_folder(None, "Hogar").unwrap();
    let kept = vault.save(Draft { folder: Some(folder), ..login("Luna", "first") }).unwrap();
    vault.add_file(&kept, "a.txt", b"fictional text").unwrap();
    let gone = vault.save(login("Sol", "x")).unwrap();
    let path = dir.path().join("copy.vaultvlv");
    backup::export(&vault, &path).unwrap();

    std::thread::sleep(std::time::Duration::from_millis(5));
    let mut draft = vault.edit(&kept).unwrap();
    draft.fields[1].value = Zeroizing::new("second".into());
    vault.save(draft).unwrap();
    vault.delete(std::slice::from_ref(&gone)).unwrap();
    vault.erase(std::slice::from_ref(&gone)).unwrap();
    vault.save(login("Nube", "y")).unwrap();

    let mut incoming = Incoming::read(std::fs::File::open(&path).unwrap()).unwrap();
    assert_eq!(incoming.info(vault.contents().ok()).unwrap_err().code, "locked");
    incoming.open(PASSWORD).unwrap();
    assert_eq!(incoming.info(vault.contents().ok()).unwrap(), backup::Info { total: 2, new: 1, newer: 0 });
    assert_eq!(incoming.merge(&mut vault).unwrap().count, 1);
    assert_eq!(titles(&vault, Place2::All, ""), ["Luna", "Nube", "Sol"]);
    assert_eq!(vault.item(&kept).unwrap().password(), Some("second"));
    assert_eq!(incoming.merge(&mut vault).unwrap().count, 0);

    // In a vault of its own, with a folder of the same name.
    let mut other = self::place();
    let own = other.vault.save_folder(None, "hogar").unwrap();
    assert_eq!(incoming.merge(&mut other.vault).unwrap().count, 2);
    assert_eq!(other.vault.item(&kept).unwrap().folder, Some(own));
    let file = other.vault.show(&kept).unwrap().files.remove(0);
    assert!(other.vault.file(&kept, &file.id).is_ok());
}

#[test]
fn the_report_finds_what_needs_attention() {
    let Place { mut vault, .. } = place();
    vault.save(login("Weak", "faro123")).unwrap();
    vault.save(login("One", "Marea-Cobre-71-Nogal")).unwrap();
    let two = vault.save(login("Two", "Marea-Cobre-71-Nogal")).unwrap();
    let gone = vault.save(login("Gone", "faro123")).unwrap();
    vault.delete(&[gone]).unwrap();
    let found = report(&vault, now()).unwrap();
    let names = |rows: &[Row]| rows.iter().map(|row| row.title.clone()).collect::<Vec<_>>();
    assert_eq!((found.total, names(&found.weak), found.old.len()), (3, vec!["Weak".into()], 0));
    assert_eq!((found.reused.len(), names(&found.reused[0])), (1, vec!["One".into(), "Two".into()]));
    assert_eq!(report(&vault, now() + 366 * DAY).unwrap().old.len(), 3);
    let shown = vault.show(&two).unwrap();
    assert!(shown.reused == 1 && shown.strength.unwrap() >= crate::report::FAIR);
}

#[test]
fn a_newer_item_of_a_backup_does_not_take_what_is_only_here() {
    let Place { dir, mut vault, .. } = place();
    let id = vault.save(Draft { notes: Zeroizing::new("here".into()), ..login("Luna", "first") }).unwrap();
    let path = dir.path().join("copy.vaultvlv");
    backup::export(&vault, &path).unwrap();
    let read = || {
        let mut incoming = Incoming::read(std::fs::File::open(&path).unwrap()).unwrap();
        incoming.open(PASSWORD).unwrap();
        incoming
    };
    let mut other = tempfile::tempdir().map(|dir| (Vault::load(dir.path()).unwrap(), dir)).unwrap();
    read().adopt(&mut other.0, PASSWORD).unwrap();

    vault.add_file(&id, "a.txt", b"fictional text").unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    let mut draft = other.0.edit(&id).unwrap();
    (draft.fields[1].value, draft.notes) = (Zeroizing::new("second".into()), Zeroizing::new("there".into()));
    other.0.save(draft).unwrap();
    other.0.delete(std::slice::from_ref(&id)).unwrap();
    backup::export(&other.0, &path).unwrap();

    assert_eq!(read().merge(&mut vault).unwrap().count, 1);
    let shown = vault.show(&id).unwrap();
    assert_eq!((vault.item(&id).unwrap().password(), shown.row.deleted), (Some("second"), None));
    let old: Vec<_> = (0..shown.old.len()).map(|at| vault.secret(&id, &Part::Old(at)).unwrap().to_string()).collect();
    assert!(old.contains(&"first".into()) && old.contains(&"here".into()) && old.len() == 2, "{old:?}");
    vault.unlock(PASSWORD).unwrap();
    assert!(vault.file(&id, &shown.files[0].id).is_ok());
    assert_eq!(read().merge(&mut vault).unwrap().count, 0);
}

#[test]
fn a_damaged_attachment_does_not_stop_a_backup() {
    let Place { dir, mut vault, .. } = place();
    let id = vault.save(login("Luna", "x")).unwrap();
    vault.add_file(&id, "bad.txt", b"fictional").unwrap();
    vault.add_file(&id, "good.txt", b"fictional").unwrap();
    let file = vault.show(&id).unwrap().files.remove(0);
    std::fs::write(dir.path().join(FILES).join(&file.id), b"nothing").unwrap();
    let path = dir.path().join("copy.vaultvlv");
    let lost = vec!["bad.txt".to_owned()];
    assert_eq!(backup::export(&vault, &path).unwrap(), backup::Done { count: 1, lost: lost.clone() });
    let other = tempfile::tempdir().unwrap();
    let mut mac = Vault::load(other.path()).unwrap();
    let mut incoming = Incoming::read(std::fs::File::open(&path).unwrap()).unwrap();
    assert_eq!(incoming.adopt(&mut mac, PASSWORD).unwrap(), backup::Done { count: 1, lost });
}

#[test]
fn what_was_being_written_survives_another_password() {
    let Place { mut vault, recovery, .. } = place();
    vault.keep_draft(Some(&login("Luna", "half"))).unwrap();
    vault.lock();
    vault.unlock(&recovery).unwrap();
    vault.change_password(None, "fictional new").unwrap();
    assert_eq!(vault.draft().unwrap().unwrap().title, "Luna");
}
