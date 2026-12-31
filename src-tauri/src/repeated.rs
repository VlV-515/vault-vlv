//! Finds what an import would bring twice: the same item again, or the same thing kept in another
//! way, like a card that is also a note. It only suggests. The user decides.

use crate::import::print;
use crate::model::{Contents, Item, Kind, Row};
use crate::vault::plain;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// Shorter than this, two numbers can be equal by chance.
const SHORTEST: usize = 8;
/// A note has other numbers too, so it needs one as long as that of a card.
const SHORTEST_IN_NOTE: usize = 12;

#[derive(Debug, Clone, Serialize)]
pub struct Has {
    pub name: String,
    pub label: String,
}

/// One of the items that repeat. It says which fields it has, never what a hidden one says.
#[derive(Debug, Clone, Serialize)]
pub struct One {
    /// Its line in the file. `None` if it is already in the vault.
    pub line: Option<u64>,
    pub row: Row,
    pub folder: Option<String>,
    pub has: Vec<Has>,
    pub notes: bool,
    /// Its place among the items of the file.
    #[serde(skip)]
    pub at: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// They say exactly the same.
    Same,
    /// The same user in the same page.
    Account,
    /// The same number.
    Number,
    /// A note with the name of something that has a kind of its own.
    Title,
}

#[derive(Debug, Clone, Serialize)]
pub struct Group {
    pub why: Why,
    /// The one to keep. `None` if each one has something that the others do not.
    pub best: Option<usize>,
    pub ones: Vec<One>,
    /// The places of all the items of the file that are in it, also the copies that are not shown.
    #[serde(rename = "copies", serialize_with = "count")]
    pub entries: Vec<usize>,
}

fn count<S: serde::Serializer>(entries: &[usize], to: S) -> Result<S::Ok, S::Error> {
    to.serialize_u64(entries.len() as u64)
}

/// An item of the file, with its line and the name of its folder.
pub struct Entry<'a> {
    pub item: &'a Item,
    pub folder: Option<&'a str>,
    pub line: u64,
}

fn digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

/// The only long number of a note. With more than one, it is not about one thing.
fn number_in(note: &str) -> Option<String> {
    let runs = note.split(|c: char| !(c.is_ascii_digit() || c == ' ' || c == '-'));
    let found: HashSet<String> = runs.map(digits).filter(|run| run.len() >= SHORTEST_IN_NOTE).collect();
    if found.len() == 1 { found.into_iter().next() } else { None }
}

fn host(address: &str) -> String {
    let address = address.trim().to_lowercase();
    let host = address.split("://").last().unwrap_or_default().split(['/', '?', '#']).next().unwrap_or_default();
    host.strip_prefix("www.").unwrap_or(host).to_owned()
}

/// Two items with the same key are about the same thing.
fn keys(item: &Item) -> Vec<(Why, String)> {
    let value = |name: &str| item.field(name).map(|field| field.value.trim()).filter(|value| !value.is_empty());
    match item.kind {
        Kind::Login => match (value("website").map(host), value("username")) {
            (Some(host), Some(user)) if !host.is_empty() => vec![(Why::Account, format!("{host}\0{}", plain(user)))],
            _ => Vec::new(),
        },
        Kind::Note => number_in(&item.notes).map(|number| (Why::Number, number)).into_iter().collect(),
        _ => ["number", "account"]
            .iter()
            .filter_map(|name| value(name))
            .map(digits)
            .filter(|number| number.len() >= SHORTEST && number.chars().any(|digit| digit != '0'))
            .map(|number| (Why::Number, number))
            .collect(),
    }
}

/// Whether `one` has all that `other` says.
fn covers(one: &Item, other: &Item) -> bool {
    let has = |text: &str| {
        let text = text.trim();
        text.is_empty() || one.notes.contains(text) || one.fields.iter().any(|field| field.value.trim() == text)
    };
    other.fields.iter().all(|field| has(&field.value)) && has(&other.notes)
}

fn best(items: &[&Item]) -> Option<usize> {
    let all = |at: &usize| items.iter().all(|other| covers(items[*at], other));
    let typed: Vec<usize> = (0..items.len()).filter(|at| items[*at].kind != Kind::Note).collect();
    // What has a kind of its own can be searched, copied and hidden by parts.
    if let [only] = typed[..]
        && items.len() > 1
    {
        return Some(only);
    }
    (0..items.len()).find(all)
}

fn root(links: &mut [usize], mut at: usize) -> usize {
    while links[at] != at {
        links[at] = links[links[at]];
        at = links[at];
    }
    at
}

pub fn find(contents: &Contents, entries: &[Entry]) -> Vec<Group> {
    let own = contents.items.iter().filter(|item| item.deleted.is_none());
    // The ones of the vault go first, so they are the ones that stay when all is the same.
    let all: Vec<(&Item, Option<usize>)> =
        own.map(|item| (item, None)).chain(entries.iter().enumerate().map(|(at, entry)| (entry.item, Some(at)))).collect();
    let mut links: Vec<usize> = (0..all.len()).collect();
    let mut first = HashMap::new();
    // For each one, the first that says exactly the same.
    let same: Vec<usize> = all.iter().enumerate().map(|(at, (item, _))| *first.entry(print(item)).or_insert(at)).collect();
    let mut reasons: Vec<(usize, Why)> = Vec::new();
    let mut seen: HashMap<(Why, String), usize> = HashMap::new();
    let mut titles: HashMap<String, (Vec<usize>, Vec<usize>)> = HashMap::new();
    for at in 0..all.len() {
        if same[at] != at {
            links[at] = root(&mut links, same[at]);
            continue;
        }
        let item = all[at].0;
        for key in keys(item) {
            let why = key.0;
            let other = *seen.entry(key).or_insert(at);
            if other != at {
                let (a, b) = (root(&mut links, at), root(&mut links, other));
                links[a.max(b)] = a.min(b);
                reasons.push((at, why));
            }
        }
        // A page and a note with its name are usually two different things.
        if item.kind != Kind::Login {
            let (notes, typed) = titles.entry(plain(&item.title)).or_default();
            if item.kind == Kind::Note { notes.push(at) } else { typed.push(at) }
        }
    }
    for (notes, typed) in titles.values() {
        if let ([note], [other]) = (&notes[..], &typed[..]) {
            let (a, b) = (root(&mut links, *note), root(&mut links, *other));
            if a != b {
                links[a.max(b)] = a.min(b);
                reasons.push((*note, Why::Title));
            }
        }
    }
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut places = HashMap::new();
    for at in 0..all.len() {
        let place = *places.entry(root(&mut links, at)).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[place].push(at);
    }
    let folder =
        |id: &Option<String>| contents.folders.iter().find(|one| Some(&one.id) == id.as_ref()).map(|one| one.name.clone());
    let show = |at: usize| {
        let (item, entry) = all[at];
        let filled = item.fields.iter().filter(|field| !field.value.is_empty());
        One {
            line: entry.map(|entry| entries[entry].line),
            row: item.row(),
            folder: entry.map_or_else(|| folder(&item.folder), |entry| entries[entry].folder.map(Into::into)),
            has: filled.map(|field| Has { name: field.name.clone(), label: field.label.clone() }).collect(),
            notes: !item.notes.trim().is_empty(),
            at: entry,
        }
    };
    let places = |group: &[usize]| group.iter().filter_map(|at| all[*at].1).collect::<Vec<_>>();
    let mut found = Vec::new();
    for group in groups {
        // What repeats only inside the vault is not about this file.
        if group.len() < 2 || group.iter().all(|at| all[*at].1.is_none()) {
            continue;
        }
        let distinct: Vec<usize> = group.iter().copied().filter(|at| same[*at] == *at).collect();
        if distinct.len() == 1 {
            found.push(Group {
                why: Why::Same,
                best: Some(0),
                entries: places(&group),
                ones: group.into_iter().map(show).collect(),
            });
            continue;
        }
        // Two of the vault that look alike, and another copy of one of them: only the copy is new.
        if distinct.iter().all(|at| all[*at].1.is_none()) {
            for one in &distinct {
                let copies: Vec<usize> = group.iter().copied().filter(|at| same[*at] == *one).collect();
                if copies.len() > 1 {
                    found.push(Group {
                        why: Why::Same,
                        best: Some(0),
                        entries: places(&copies),
                        ones: copies.into_iter().map(show).collect(),
                    });
                }
            }
            continue;
        }
        let why = reasons.iter().find(|(at, _)| group.contains(at)).map_or(Why::Title, |(_, why)| *why);
        let items: Vec<&Item> = distinct.iter().map(|at| all[*at].0).collect();
        found.push(Group { why, best: best(&items), entries: places(&group), ones: distinct.into_iter().map(show).collect() });
    }
    // What needs a decision goes first.
    found.sort_by_key(|group| group.why == Why::Same);
    found
}

/// Fields that only hold what LastPass writes for an empty date.
pub fn is_empty_date(label: &str, value: &str) -> bool {
    label.contains("date") && value.trim() == ","
}
