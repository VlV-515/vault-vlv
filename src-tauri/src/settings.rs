//! The settings. They are not secret, and are needed while the vault is closed.

use crate::error::Result;
use crate::vault::write_whole;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    #[serde(rename = "en")]
    English,
    #[serde(rename = "es")]
    Spanish,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    #[default]
    Title,
    Updated,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shortcut {
    pub keys: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: Language,
    pub theme: Theme,
    pub sort: Sort,
    /// Minutes without use. 0 is never.
    pub lock_after: u32,
    /// Seconds that a copy stays in the clipboard. 0 is always.
    pub clear_after: u32,
    pub menu_bar: bool,
    pub shortcut: Option<Shortcut>,
    /// The quick panel writes in the app in front.
    pub paste: bool,
    pub auto_update: bool,
    /// Last backup.
    pub backup: Option<i64>,
    /// The language was already chosen.
    pub welcomed: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::default(),
            theme: Theme::default(),
            sort: Sort::default(),
            lock_after: 5,
            clear_after: 30,
            menu_bar: true,
            shortcut: Some(Shortcut { keys: "control+alt+KeyV".into(), label: "⌃⌥V".into() }),
            paste: false,
            auto_update: true,
            backup: None,
            welcomed: false,
        }
    }
}

impl Settings {
    /// Something unreadable is not a reason to keep the user out.
    pub fn read(dir: &Path) -> Self {
        let text = std::fs::read(dir.join("settings.json")).unwrap_or_default();
        serde_json::from_slice(&text).unwrap_or_default()
    }

    pub fn write(&self, dir: &Path) -> Result<()> {
        write_whole(&dir.join("settings.json"), &serde_json::to_vec_pretty(self)?)
    }
}
