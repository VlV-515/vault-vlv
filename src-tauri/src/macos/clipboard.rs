//! What is copied: hidden from clipboard managers, only on this Mac, and gone after a while.

use objc2::rc::Retained;
use objc2_app_kit::{NSPasteboard, NSPasteboardContentsOptions, NSPasteboardTypeString};
use objc2_foundation::{NSArray, NSData, NSString};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::time::Duration;
use tauri::AppHandle;
use zeroize::Zeroizing;

/// Clipboard managers, Paste vlv among them, skip what carries this type.
const CONCEALED: &str = "org.nspasteboard.ConcealedType";
const NOTHING: isize = -1;

/// Tests use one of their own: the real one belongs to the user.
static PRIVATE: AtomicBool = AtomicBool::new(false);

pub fn use_private() {
    PRIVATE.store(true, Ordering::SeqCst);
}

fn board() -> Retained<NSPasteboard> {
    if PRIVATE.load(Ordering::SeqCst) {
        NSPasteboard::pasteboardWithName(&NSString::from_str(&format!("dev.vlv.vaultvlv.test.{}", std::process::id())))
    } else {
        NSPasteboard::generalPasteboard()
    }
}

/// Change count of the clipboard while it holds something of the vault.
static PENDING: AtomicIsize = AtomicIsize::new(NOTHING);

/// `seconds` is how long it stays, unless something else is copied. 0 is always.
pub fn copy(app: &AppHandle, text: Zeroizing<String>, seconds: u32) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let board = board();
        // Not to the other devices of the user.
        board.prepareForNewContentsWithOptions(NSPasteboardContentsOptions::CurrentHostOnly);
        let concealed = NSString::from_str(CONCEALED);
        // SAFETY: a constant string of AppKit.
        let plain = unsafe { NSPasteboardTypeString };
        // SAFETY: without an owner, nobody is asked for the data later.
        unsafe { board.addTypes_owner(&NSArray::from_slice(&[plain, &concealed]), None) };
        board.setString_forType(&NSString::from_str(&text), plain);
        board.setData_forType(Some(&NSData::new()), &concealed);
        let stamp = board.changeCount();
        PENDING.store(stamp, Ordering::SeqCst);
        if seconds == 0 {
            return;
        }
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(seconds.into()));
            let _ = handle.run_on_main_thread(move || clear_if(stamp));
        });
    });
}

/// Only if it still is what was copied.
fn clear_if(stamp: isize) {
    let board = board();
    if PENDING.load(Ordering::SeqCst) == stamp && board.changeCount() == stamp {
        board.clearContents();
        PENDING.store(NOTHING, Ordering::SeqCst);
    }
}

pub fn clear(app: &AppHandle) {
    let _ = app.run_on_main_thread(clear_now);
}

/// Must run on the main thread. Also when the app quits: nobody would do it later.
pub fn clear_now() {
    clear_if(PENDING.load(Ordering::SeqCst));
}

/// The text and the types, for the tests.
#[cfg(debug_assertions)]
pub fn look() -> (Option<String>, Vec<String>) {
    let board = board();
    // SAFETY: a constant string of AppKit.
    let text = board.stringForType(unsafe { NSPasteboardTypeString }).map(|text| text.to_string());
    (text, board.types().map(|types| types.iter().map(|kind| kind.to_string()).collect()).unwrap_or_default())
}
