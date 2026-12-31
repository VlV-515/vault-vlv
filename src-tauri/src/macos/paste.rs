//! Sends Command-V to the app in front. macOS asks the user for permission first.

use objc2_application_services::{AXIsProcessTrusted, AXIsProcessTrustedWithOptions, kAXTrustedCheckOptionPrompt};
use objc2_core_foundation::CFDictionary;
use objc2_core_graphics::{CGEvent, CGEventFlags, CGEventSource, CGEventSourceStateID, CGEventTapLocation};
use objc2_foundation::{NSDictionary, NSNumber, NSString};

/// `kVK_ANSI_V`
const KEY_V: u16 = 9;

pub fn is_trusted() -> bool {
    // SAFETY: it only asks.
    unsafe { AXIsProcessTrusted() }
}

/// Shows the window of the system that leads to the Accessibility settings.
pub fn ask_for_trust() {
    // SAFETY: a constant string of the system.
    let key = NSString::from_str(&unsafe { kAXTrustedCheckOptionPrompt }.to_string());
    let options = NSDictionary::from_slices(&[&*key], &[&*NSNumber::new_bool(true)]);
    // SAFETY: `NSDictionary` and `CFDictionary` are the same object.
    let options = unsafe { &*objc2::rc::Retained::as_ptr(&options).cast::<CFDictionary>() };
    // SAFETY: the options have the key and the kind of value that it expects.
    unsafe { AXIsProcessTrustedWithOptions(Some(options)) };
}

pub fn send_command_v() {
    let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState);
    for down in [true, false] {
        let Some(event) = CGEvent::new_keyboard_event(source.as_deref(), KEY_V, down) else { continue };
        CGEvent::set_flags(Some(&event), CGEventFlags::MaskCommand);
        CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
    }
}
