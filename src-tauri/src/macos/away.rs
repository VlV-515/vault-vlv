//! Knows when the user leaves: the Mac sleeps, its screens turn off or lock, or another user comes.

use block2::RcBlock;
use objc2_app_kit::{
    NSWorkspace, NSWorkspaceScreensDidSleepNotification, NSWorkspaceSessionDidResignActiveNotification,
    NSWorkspaceWillSleepNotification,
};
use objc2_foundation::{NSDistributedNotificationCenter, NSNotification, NSString};
use std::ptr::NonNull;

/// Call once, on the main thread.
pub fn on_leave(run: impl Fn() + Clone + 'static) {
    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    // SAFETY: constant strings of AppKit.
    let names = unsafe {
        [NSWorkspaceWillSleepNotification, NSWorkspaceScreensDidSleepNotification, NSWorkspaceSessionDidResignActiveNotification]
    };
    let block = RcBlock::new(move |_: NonNull<NSNotification>| run());
    for name in names {
        // SAFETY: AppKit posts these on the main thread. The observer lives as long as the app.
        std::mem::forget(unsafe { center.addObserverForName_object_queue_usingBlock(Some(name), None, None, &block) });
    }
    let locked = NSString::from_str("com.apple.screenIsLocked");
    let center = NSDistributedNotificationCenter::defaultCenter();
    // SAFETY: the same, and the main thread receives it because it asks for it.
    std::mem::forget(unsafe { center.addObserverForName_object_queue_usingBlock(Some(&locked), None, None, &block) });
}
