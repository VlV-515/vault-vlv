//! What is copied: hidden from clipboard managers, only on this Mac, and gone after a while.

use objc2_app_kit::{NSPasteboard, NSPasteboardContentsOptions, NSPasteboardTypeString};
use objc2_foundation::{NSArray, NSData, NSString};
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::Duration;
use tauri::AppHandle;
use zeroize::Zeroizing;

/// Clipboard managers, Paste vlv among them, skip what carries this type.
const CONCEALED: &str = "org.nspasteboard.ConcealedType";
const NOTHING: isize = -1;

/// Change count of the clipboard while it holds something of the vault.
static PENDING: AtomicIsize = AtomicIsize::new(NOTHING);

/// `seconds` is how long it stays, unless something else is copied. 0 is always.
pub fn copy(app: &AppHandle, text: Zeroizing<String>, seconds: u32) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let board = NSPasteboard::generalPasteboard();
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
    let board = NSPasteboard::generalPasteboard();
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
