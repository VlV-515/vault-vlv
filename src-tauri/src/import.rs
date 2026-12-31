//! Reads what LastPass and other password managers export as CSV. The file is only read: nothing
//! goes in until the user accepts.

use crate::error::{AppError, Result};
use crate::model::{Contents, Field, FieldKind, Folder, Item, Kind, Secret};
use crate::repeated::{self, Entry, Group, Why};
use crate::vault::{Vault, new_id, now, plain};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use zeroize::Zeroizing;

/// LastPass writes these addresses in what is not a web page.
const NOTE: &str = "http://sn";
const GROUP: &str = "http://group";
const MOST: usize = 50_000;
/// Columns that say nothing worth keeping.
const NOISE: [&str; 10] =
    ["type", "reprompt", "archived", "id", "guid", "uuid", "favorite", "fav", "httprealm", "formactionorigin"];

pub struct Incoming {
    items: Vec<(Item, Option<String>)>,
    /// The line of each one in the file.
    lines: Vec<u64>,
    skipped: usize,
    /// What the user was told, to follow what they chose.
    groups: Vec<Group>,
}

#[derive(Serialize)]
pub struct Info {
    pub total: usize,
    pub kinds: BTreeMap<Kind, usize>,
    /// Already in the vault, or twice in the file.
    pub groups: Vec<Group>,
    /// Lines with nothing to keep.
    pub skipped: usize,
}

/// The names that each app gives to the same column.
const COLUMNS: [(&str, &[&str]); 8] = [
    ("title", &["name", "title", "account"]),
    ("website", &["url", "website", "login_uri", "web site", "urls"]),
    ("username", &["username", "login_username", "login name", "user name", "login", "email"]),
    ("password", &["password", "login_password"]),
    ("totp", &["totp", "login_totp", "otpauth", "otpauth url", "otp"]),
    ("notes", &["extra", "notes", "note", "comments", "comment"]),
    ("folder", &["grouping", "folder", "group", "collections"]),
    ("favorite", &["fav", "favorite"]),
];

/// LastPass keeps other kinds as a note with lines of `Label:value`.
const TYPES: [(&str, Kind); 9] = [
    ("credit card", Kind::Card),
    ("bank account", Kind::Bank),
    ("address", Kind::Identity),
    ("wi-fi password", Kind::Wifi),
    ("software license", Kind::License),
    ("server", Kind::Server),
    ("passport", Kind::Document),
    ("driver's license", Kind::Document),
    ("social security", Kind::Document),
];

fn known(kind: Kind, label: &str) -> Option<(&'static str, FieldKind)> {
    use FieldKind::{Long, Secret, Text};
    Some(match (kind, label) {
        (Kind::Card, "name on card") => ("holder", Text),
        (Kind::Card, "number") => ("number", Secret),
        (Kind::Card, "security code") => ("code", Secret),
        (Kind::Card, "expiration date") => ("expires", Text),
        (Kind::Card, "type") => ("brand", Text),
        (Kind::Bank, "bank name") => ("bank", Text),
        (Kind::Bank, "account number") => ("account", Secret),
        (Kind::Bank, "iban number") => ("iban", Secret),
        (Kind::Bank, "swift code") => ("swift", Text),
        (Kind::Bank, "pin") => ("pin", Secret),
        (Kind::Identity, "email address") => ("email", Text),
        (Kind::Identity, "address 1") => ("address", Long),
        (Kind::Identity, "birthday") => ("birthday", Text),
        (Kind::Wifi, "ssid") => ("network", Text),
        (Kind::Wifi, "connection type") => ("security", Text),
        (Kind::Wifi | Kind::Server, "password") => ("password", Secret),
        (Kind::License, "license key") => ("key", Secret),
        (Kind::License, "licensee") => ("owner", Text),
        (Kind::License, "version") => ("version", Text),
        (Kind::Server, "hostname") => ("host", Text),
        (Kind::Server, "username") => ("username", Text),
        (Kind::Document, "name") => ("name", Text),
        (Kind::Document, "number") => ("number", Secret),
        (Kind::Document, "country") => ("country", Text),
        (Kind::Document, "issued date") => ("issued", Text),
        (Kind::Document, "expiration date") => ("expires", Text),
        _ => return None,
    })
}

fn field(name: &str, label: &str, kind: FieldKind, value: &str) -> Option<Field> {
    // A password can start or end with a space.
    let value = if kind == FieldKind::Secret { value } else { value.trim() };
    (!value.trim().is_empty()).then(|| Field {
        id: new_id(),
        name: name.into(),
        label: label.into(),
        kind,
        value: Zeroizing::new(value.into()),
    })
}

/// For what this app does not know.
fn guess(label: &str, value: &str) -> FieldKind {
    let hidden = ["password", "pin", "code", "key", "number", "secret", "passphrase"].iter().any(|word| label.contains(word));
    if hidden {
        FieldKind::Secret
    } else if value.trim().contains('\n') {
        FieldKind::Long
    } else {
        FieldKind::Text
    }
}

/// Takes the lines of a LastPass note apart. `None` if it is a plain note.
fn typed(text: &str) -> Option<(Kind, Vec<Field>, Secret)> {
    let (first, rest) = text.trim_start().split_once('\n')?;
    let name = first.trim().strip_prefix("NoteType:")?.trim().to_lowercase();
    let kind = TYPES.iter().find(|(one, _)| *one == name).map_or(Kind::Note, |(_, kind)| *kind);
    let (mut lines, mut notes): (Vec<(String, Secret)>, Secret) = Default::default();
    let mut left = rest;
    while !left.is_empty() {
        let (line, next) = left.split_once('\n').unwrap_or((left, ""));
        // The notes are the last label, and take all that follows.
        if line.starts_with("Notes:") {
            notes = Zeroizing::new(left["Notes:".len()..].trim().to_owned());
            break;
        }
        match line.split_once(':') {
            Some((label, value)) if !label.is_empty() && label.len() <= 40 => {
                lines.push((label.trim().into(), Zeroizing::new(value.trim_end_matches('\r').into())));
            }
            // A value with several lines.
            _ => {
                if let Some((_, value)) = lines.last_mut() {
                    value.push('\n');
                    value.push_str(line.trim_end_matches('\r'));
                }
            }
        }
        left = next;
    }
    let fields = lines.iter().filter(|(label, _)| label != "Language").filter_map(|(label, value)| {
        let low = label.to_lowercase();
        if repeated::is_empty_date(&low, value) {
            return None;
        }
        if let Some((name, kind)) = known(kind, &low) {
            return field(name, "", kind, value);
        }
        field("", label, guess(&low, value), value)
    });
    Some((kind, fields.collect(), notes))
}

/// What an item says. Two that say the same are the same one, even with other ids.
#[derive(PartialEq, Eq)]
pub struct Print(Secret);

impl std::hash::Hash for Print {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.as_str().hash(state);
    }
}

pub fn print(item: &Item) -> Print {
    let mut text = Zeroizing::new(format!("{:?}\0{}\0{}", item.kind, item.title, item.notes.as_str()));
    let mut fields: Vec<_> = item.fields.iter().filter(|field| !field.value.is_empty()).collect();
    fields.sort_by_key(|field| (&field.name, &field.label));
    for field in fields {
        for part in [&field.name, &field.label, &*field.value] {
            text.push('\0');
            text.push_str(part);
        }
    }
    Print(text)
}

/// What the vault already says, without what was deleted.
pub fn prints(contents: &Contents) -> HashSet<Print> {
    contents.items.iter().filter(|item| item.deleted.is_none()).map(print).collect()
}

impl Incoming {
    pub fn read(bytes: &[u8]) -> Result<Self> {
        let bad = |_| AppError::new("csv", "");
        let text =
            std::str::from_utf8(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes)).map_err(|_| AppError::new("csv", ""))?;
        let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(text.as_bytes());
        let labels: Vec<String> =
            reader.headers().map_err(bad)?.iter().map(|name| name.trim().chars().take(40).collect()).collect();
        let headers: Vec<String> = labels.iter().map(|label| label.to_lowercase()).collect();
        let find = |names: &[&str]| -> Vec<usize> {
            names.iter().filter_map(|name| headers.iter().position(|header| header == name)).collect()
        };
        let mut columns: BTreeMap<&str, Vec<usize>> = COLUMNS.iter().map(|(key, names)| (*key, find(names))).collect();
        columns.retain(|_, places| !places.is_empty());
        if !columns.contains_key("password") || !(columns.contains_key("title") || columns.contains_key("website")) {
            return Err(AppError::new("csv", ""));
        }
        let (mut items, mut lines, mut skipped) = (Vec::new(), Vec::new(), 0);
        for record in reader.records() {
            let record = record.map_err(bad)?;
            let filled = |at: &usize| record.get(*at).is_some_and(|value| !value.trim().is_empty());
            // Of two columns for the same thing, the first with something.
            let place = |key: &str| columns.get(key)?.iter().copied().find(filled);
            let get = |key: &str| place(key).and_then(|at| record.get(at)).unwrap_or_default();
            let used: HashSet<usize> = columns.keys().filter_map(|key| place(key)).collect();
            // The rest is kept too: the user may delete the file after this.
            let rest = (0..record.len())
                .filter(|at| filled(at) && !used.contains(at))
                .map(|at| (labels.get(at).map_or("", String::as_str), &record[at]))
                .filter(|(label, _)| !NOISE.contains(&label.to_lowercase().as_str()));
            let rest: Vec<Field> =
                rest.filter_map(|(label, value)| field("", label, guess(&label.to_lowercase(), value), value)).collect();
            if items.len() == MOST {
                return Err(AppError::new("long", ""));
            }
            match Self::item(&get, rest) {
                Some(item) => {
                    items.push(item);
                    lines.push(record.position().map_or(0, csv::Position::line));
                }
                None => skipped += 1,
            }
        }
        if items.is_empty() { Err(AppError::new("empty", "")) } else { Ok(Self { items, lines, skipped, groups: Vec::new() }) }
    }

    fn item<'a>(get: &dyn Fn(&str) -> &'a str, rest: Vec<Field>) -> Option<(Item, Option<String>)> {
        let site = get("website").trim();
        if site == GROUP {
            return None;
        }
        let extra = get("notes");
        let (kind, mut fields, notes) = match typed(extra) {
            Some(parts) if site == NOTE => parts,
            _ if site == NOTE => (Kind::Note, Vec::new(), Zeroizing::new(extra.trim().into())),
            _ => {
                let fields = [
                    field("username", "", FieldKind::Text, get("username")),
                    field("password", "", FieldKind::Secret, get("password")),
                    field("website", "", FieldKind::Url, site),
                ];
                let fields: Vec<Field> = fields.into_iter().flatten().collect();
                let kind = if fields.is_empty() { Kind::Note } else { Kind::Login };
                (kind, fields, Zeroizing::new(extra.trim().into()))
            }
        };
        // Kept, although this app does not make the codes.
        fields.extend(field("", "2FA", FieldKind::Secret, get("totp")));
        fields.extend(rest);
        if fields.is_empty() && notes.is_empty() {
            return None;
        }
        let host = site.split("://").last().unwrap_or_default().split('/').next().unwrap_or_default();
        let title = [get("title").trim(), host, "—"].into_iter().find(|title| !title.is_empty())?.chars().take(200).collect();
        // LastPass writes folders inside others with a backslash.
        let folder = get("folder").trim().replace('\\', " / ");
        let folder = (!folder.is_empty()).then(|| folder.chars().take(80).collect());
        let time = now();
        let item = Item {
            id: new_id(),
            kind,
            title,
            folder: None,
            favorite: matches!(get("favorite").trim(), "1" | "true"),
            guarded: false,
            fields,
            notes,
            created: time,
            updated: time,
            renewed: time,
            deleted: None,
            old: Vec::new(),
            files: Vec::new(),
        };
        Some((item, folder))
    }

    pub fn info(&mut self, vault: &Vault) -> Result<Info> {
        let mut kinds = BTreeMap::new();
        for (item, _) in &self.items {
            *kinds.entry(item.kind).or_insert(0) += 1;
        }
        let entries: Vec<Entry> = self
            .items
            .iter()
            .zip(&self.lines)
            .map(|((item, folder), line)| Entry { item, folder: folder.as_deref(), line: *line })
            .collect();
        self.groups = repeated::find(vault.contents()?, &entries);
        Ok(Info { total: self.items.len(), kinds, groups: self.groups.clone(), skipped: self.skipped })
    }

    /// `choices` has one for each group: the one that stays, or `None` for all. What is not chosen
    /// waits in Deleted, unless it says the same as the one that stays. Returns how many went in.
    pub fn import(&self, vault: &mut Vault, choices: &[Option<usize>]) -> Result<usize> {
        let fits = |(group, choice): (&Group, &Option<usize>)| choice.is_none_or(|at| at < group.ones.len());
        if choices.len() != self.groups.len() || !self.groups.iter().zip(choices).all(fits) {
            return Err(AppError::new("missing", ""));
        }
        let time = now();
        // Of what repeats, only what was chosen comes.
        let mut brought = vec![true; self.items.len()];
        self.groups.iter().flat_map(|group| &group.entries).for_each(|at| brought[*at] = false);
        let (mut discarded, mut leaving) = (Vec::new(), HashSet::new());
        for (group, choice) in self.groups.iter().zip(choices) {
            for (at, one) in group.ones.iter().enumerate() {
                let stays = choice.is_none_or(|choice| choice == at);
                match one.at {
                    Some(entry) if stays => brought[entry] = true,
                    _ if stays || group.why == Why::Same => {}
                    Some(entry) => discarded.push(entry),
                    None => {
                        leaving.insert(one.row.id.as_str());
                    }
                }
            }
        }
        vault.change(|contents| {
            let gone: HashSet<Print> = contents.items.iter().filter(|item| item.deleted.is_some()).map(print).collect();
            for item in contents.items.iter_mut().filter(|item| leaving.contains(item.id.as_str())) {
                item.deleted = Some(time);
            }
            let mut add = |at: usize, deleted: Option<i64>| {
                let (item, folder) = &self.items[at];
                let folder = folder.as_ref().map(|name| folder_named(contents, name));
                contents.items.push(Item { folder, deleted, ..item.clone() });
            };
            let chosen: Vec<usize> = (0..brought.len()).filter(|at| brought[*at]).collect();
            chosen.iter().for_each(|at| add(*at, None));
            discarded.iter().filter(|at| !gone.contains(&print(&self.items[**at].0))).for_each(|at| add(*at, Some(time)));
            Ok(chosen.len())
        })
    }
}

/// The folder with that name, or a new one.
pub fn folder_named(contents: &mut Contents, name: &str) -> String {
    if let Some(folder) = contents.folders.iter().find(|folder| plain(&folder.name) == plain(name)) {
        return folder.id.clone();
    }
    let id = new_id();
    contents.folders.push(Folder { id: id.clone(), name: name.into() });
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "url,username,password,totp,extra,name,grouping,fav\n\
        https://mail.example.com,ana@example.com,\"Marea,Cobre\",JBSWY3DP,first line,Luna Mail,Home,1\n\
        https://mail.example.com,ana@example.com,\"Marea,Cobre\",JBSWY3DP,first line,Luna Mail,Home,1\n\
        http://sn,,,,\"NoteType:Credit Card\nLanguage:en-US\nName on Card:Ana Demo\nType:Demo\nNumber:0000 0000 0000 1234\nSecurity Code:000\nStart Date:,\nExpiration Date:August,2029\nNotes:Call first\nthen pay: later\",Blue card,Home\\Cards,0\n\
        http://sn,,,,\"NoteType:Custom_1\nCandle:red\nSecret word:luna\nAddress:Street 1\nTown\nNotes:\",Mine,,0\n\
        http://sn,,,,only words,Garage,,0\n\
        http://group,,,,,Empty,Home,0\n";

    fn vault() -> (tempfile::TempDir, Vault) {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = Vault::load(dir.path()).unwrap();
        vault.create("fictional one").unwrap();
        (dir, vault)
    }

    #[test]
    fn a_file_of_lastpass_goes_in_once() {
        let (_dir, mut vault) = vault();
        let mut incoming = Incoming::read(FILE.as_bytes()).unwrap();
        let info = incoming.info(&vault).unwrap();
        let lines: Vec<_> = info.groups[0].ones.iter().map(|one| one.line).collect();
        assert_eq!((info.groups[0].why, info.groups[0].best, lines), (Why::Same, Some(0), vec![Some(2), Some(3)]));
        assert_eq!(
            (info.total, info.groups.len(), info.skipped, info.kinds[&Kind::Login], info.kinds[&Kind::Note]),
            (5, 1, 1, 2, 2)
        );
        assert_eq!(incoming.import(&mut vault, &[Some(0)]).unwrap(), 4);
        let info = incoming.info(&vault).unwrap();
        assert!(info.groups.iter().all(|group| group.why == Why::Same && group.ones[0].line.is_none()));
        assert_eq!(incoming.import(&mut vault, &vec![Some(0); info.groups.len()]).unwrap(), 0);

        let contents = vault.contents().unwrap();
        let item = |title: &str| contents.items.iter().find(|item| item.title == title).unwrap();
        let value = |title: &str, name: &str| item(title).field(name).unwrap().value.to_string();
        assert_eq!((value("Luna Mail", "password").as_str(), item("Luna Mail").favorite), ("Marea,Cobre", true));
        assert_eq!(item("Luna Mail").fields.iter().find(|field| field.label == "2FA").unwrap().value.as_str(), "JBSWY3DP");
        assert_eq!(
            (value("Blue card", "number").as_str(), value("Blue card", "expires").as_str()),
            ("0000 0000 0000 1234", "August,2029")
        );
        assert_eq!(item("Blue card").notes.as_str(), "Call first\nthen pay: later");
        let mine: Vec<_> =
            item("Mine").fields.iter().map(|field| (field.label.as_str(), field.kind, field.value.as_str())).collect();
        assert_eq!(
            mine,
            [
                ("Candle", FieldKind::Text, "red"),
                ("Secret word", FieldKind::Secret, "luna"),
                ("Address", FieldKind::Long, "Street 1\nTown")
            ]
        );
        assert_eq!(item("Garage").notes.as_str(), "only words");
        let folders: Vec<_> = contents.folders.iter().map(|folder| folder.name.as_str()).collect();
        assert_eq!(folders, ["Home", "Home / Cards"]);
    }

    #[test]
    fn other_apps_name_the_columns_in_their_way() {
        let read = |text: &str| Incoming::read(text.as_bytes());
        let chrome = read("\u{feff}name,url,username,password,note\n,https://example.com/in,ana,Marea 44,hello\n").unwrap();
        assert_eq!((chrome.items[0].0.title.as_str(), chrome.items[0].0.notes.as_str()), ("example.com", "hello"));
        let other = read("name,type,login_uri,login_username,login_password,email,fields\nLuna,login,x.example,,\" two \",ana@example.com,\"Door: 4\nFloor: 2\"\n").unwrap();
        let said: Vec<_> =
            other.items[0].0.fields.iter().map(|one| (one.name.as_str(), one.label.as_str(), one.value.as_str())).collect();
        assert_eq!(
            said,
            [
                ("username", "", "ana@example.com"),
                ("password", "", " two "),
                ("website", "", "x.example"),
                ("", "fields", "Door: 4\nFloor: 2")
            ]
        );
        assert!(read("Title,URL,Username,Password,Notes,OTPAuth\nLuna,https://example.com,ana,x,,\n").is_ok());
        for wrong in ["", "one,two\n1,2\n", "name,password\n"] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
        assert!(Incoming::read(b"name,password\n\xff\xfe,x\n").is_err());
    }

    #[test]
    fn what_repeats_in_another_way_is_for_the_user_to_choose() {
        let (_dir, mut vault) = vault();
        let head = "url,username,password,totp,extra,name,grouping,fav\n";
        let card = "http://sn,,,,\"NoteType:Credit Card\nName on Card:Ana\nNumber:4000 1234 0000 5678\nStart Date:,\nNotes:\",Blue card,,0\n";
        let note = "http://sn,,,,\"My card 4000-1234-0000-5678, call first\",Old note,Home,0\n";
        let read = |rest: &str| Incoming::read(format!("{head}{rest}").as_bytes()).unwrap();

        let mut first = read(note);
        assert!(first.info(&vault).unwrap().groups.is_empty());
        first.import(&mut vault, &[]).unwrap();

        // The note is here and the card is in the file.
        let mut second = read(card);
        let info = second.info(&vault).unwrap();
        let group = &info.groups[0];
        assert_eq!((group.why, group.best, group.ones[0].line, group.ones[1].line), (Why::Number, Some(1), None, Some(2)));
        assert_eq!(group.ones[1].has.len(), 2);
        assert_eq!(second.import(&mut vault, &[]).unwrap_err().code, "missing");
        assert_eq!(second.import(&mut vault, &[Some(2)]).unwrap_err().code, "missing");
        assert_eq!(second.import(&mut vault, &[Some(1)]).unwrap(), 1);
        let state = |vault: &Vault| {
            let items = &vault.contents().unwrap().items;
            items.iter().map(|item| (item.title.clone(), item.deleted.is_some())).collect::<Vec<_>>()
        };
        assert_eq!(state(&vault), [("Old note".into(), true), ("Blue card".into(), false)]);

        // Both in the file again: the note is already in Deleted, and does not pile up.
        let mut third = read(&format!("{note}{card}{note}"));
        let info = third.info(&vault).unwrap();
        assert_eq!((info.groups.len(), info.groups[0].ones.len(), info.groups[0].best), (1, 2, Some(0)));
        assert_eq!(third.import(&mut vault, &[Some(0)]).unwrap(), 0);
        assert_eq!(state(&vault).len(), 2);
        // Or all of them.
        assert_eq!(third.import(&mut vault, &[None]).unwrap(), 1);
        assert_eq!(state(&vault).len(), 3);
    }

    #[test]
    fn different_things_are_not_taken_for_repeated() {
        let (_dir, vault) = vault();
        let groups = |rest: &str| {
            let text = format!("url,username,password,totp,extra,name,grouping,fav\n{rest}");
            Incoming::read(text.as_bytes()).unwrap().info(&vault).unwrap().groups
        };
        assert!(
            groups("https://a.example,ana,x,,,Shop,,0\nhttps://a.example,luz,x,,,Shop,,0\nhttp://sn,,,,codes,Shop,,0\n")
                .is_empty()
        );
        let card = |number: &str| format!("http://sn,,,,\"NoteType:Credit Card\nNumber:{number}\nNotes:\",Visa,,0\n");
        assert!(groups(&format!("{}{}", card("4000 1234 0000 5678"), card("4000 1234 0000 9999"))).is_empty());
        // The same user with another password: nobody knows which one is right.
        let two = groups("https://www.a.example/in,ana,old,,,A,,0\nhttps://a.example,Ana,new,,,B,,0\n");
        assert_eq!((two.len(), two[0].why, two[0].best), (1, Why::Account, None));
        // One has all that the other says.
        let two = groups("https://a.example,ana,x,,,A,,0\nhttps://a.example,ana,x,,more,A,,0\n");
        assert_eq!(two[0].best, Some(1));
        assert_eq!(groups(&format!("http://sn,,,,anything,visa,,0\n{}", card("1")))[0].why, Why::Title);
    }
}
