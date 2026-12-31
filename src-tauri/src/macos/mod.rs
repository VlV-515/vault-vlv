//! What needs AppKit. The only place with `unsafe`.
#![allow(unsafe_code)]

pub mod away;
pub mod clipboard;
pub mod login_item;
pub mod panel;
pub mod paste;

use crate::error::{AppError, Result};
use objc2_foundation::{NSFileManager, NSURL};
use std::path::Path;

/// A loose binary, as in development, cannot open at login or replace itself.
pub fn is_packaged() -> bool {
    std::env::current_exe().is_ok_and(|path| path.to_string_lossy().contains(".app/Contents/MacOS/"))
}

/// macOS would change `"` and `--` while writing, and in a password they mean something.
/// Only for this app, and before its windows exist.
pub fn keep_plain_signs() {
    use objc2_foundation::{NSDictionary, NSNumber, NSUserDefaults, ns_string};
    let keys = [
        ns_string!("WebAutomaticQuoteSubstitutionEnabled"),
        ns_string!("WebAutomaticDashSubstitutionEnabled"),
        ns_string!("WebAutomaticTextReplacementEnabled"),
        ns_string!("WebAutomaticSpellingCorrectionEnabled"),
    ];
    let off = NSNumber::new_bool(false);
    let values = NSDictionary::from_slices(&keys, &[off.as_ref(), off.as_ref(), off.as_ref(), off.as_ref()]);
    // SAFETY: the keys are strings and the values are numbers, as macOS asks for.
    unsafe { NSUserDefaults::standardUserDefaults().registerDefaults(&values) };
}

pub fn trash(path: &Path) -> Result<()> {
    let url = NSURL::from_file_path(path).ok_or_else(|| AppError::new("trash", ""))?;
    NSFileManager::defaultManager()
        .trashItemAtURL_resultingItemURL_error(&url, None)
        .map_err(|error| AppError::new("trash", error.localizedDescription().to_string()))
}
