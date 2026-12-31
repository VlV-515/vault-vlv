//! Which passwords need attention. All of it happens here, without asking anyone.

use crate::error::Result;
use crate::model::{Item, Report, Row};
use crate::vault::{Vault, hints, plain};
use std::collections::BTreeMap;

/// Below this, a password is weak. From 0 to 4.
pub const FAIR: u8 = 3;
const YEAR: i64 = 365 * 86_400_000;

/// How hard it is to guess, from 0 to 4. `hints` are words that a guesser would know.
pub fn strength(password: &str, hints: &[&str]) -> u8 {
    // More than this takes long to measure, and is already strong.
    let start: String = password.chars().take(100).collect();
    let start = zeroize::Zeroizing::new(start);
    u8::from(zxcvbn::zxcvbn(&start, hints).score())
}

pub fn report(vault: &Vault, now: i64) -> Result<Report> {
    let items: Vec<&Item> =
        vault.contents()?.items.iter().filter(|item| item.deleted.is_none() && item.password().is_some()).collect();
    let sorted = |mut rows: Vec<Row>| {
        rows.sort_by_cached_key(|row| plain(&row.title));
        rows
    };
    let pick = |test: &dyn Fn(&Item) -> bool| sorted(items.iter().filter(|item| test(item)).map(|item| item.row()).collect());
    let mut same: BTreeMap<&str, Vec<Row>> = BTreeMap::new();
    for item in &items {
        same.entry(item.password().unwrap_or_default()).or_default().push(item.row());
    }
    let mut reused: Vec<Vec<Row>> = same.into_values().filter(|rows| rows.len() > 1).map(sorted).collect();
    reused.sort_by_key(|rows| (std::cmp::Reverse(rows.len()), plain(&rows[0].title)));
    Ok(Report {
        total: items.len(),
        weak: pick(&|item| strength(item.password().unwrap_or_default(), &hints(item)) < FAIR),
        reused,
        old: pick(&|item| now - item.renewed > YEAR),
    })
}
