//! Closes the vault: when the user asks, when nobody uses it, and when the Mac sleeps or its
//! screen locks.

use crate::commands::Safe;
use crate::vault::now;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// Tells both windows to look at the state again.
pub fn tell(app: &AppHandle) {
    let _ = app.emit("vault-state", ());
}

pub fn lock(app: &AppHandle) {
    let closed = app.state::<Safe>().with(|vault| {
        let open = vault.is_open();
        vault.lock();
        Ok(open)
    });
    if closed.unwrap_or(false) {
        tell(app);
    }
}

/// Looks at the time only while the vault is open.
pub fn opened(app: &AppHandle) {
    static RUNNING: AtomicBool = AtomicBool::new(false);
    tell(app);
    if RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(5));
            let safe = app.state::<Safe>();
            let minutes = safe.settings().lock_after;
            let looked = safe.with(|vault| {
                let closed = vault.lock_if_idle(minutes, now());
                // In here, so that opening it at this moment starts another watch.
                RUNNING.store(vault.is_open(), Ordering::SeqCst);
                Ok((closed, vault.is_open()))
            });
            let Ok((closed, open)) = looked else { continue };
            if closed {
                tell(&app);
            }
            if !open {
                return;
            }
        }
    });
}
