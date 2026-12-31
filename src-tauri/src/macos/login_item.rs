//! Opens the app when the user logs in. macOS keeps the setting, so it is never saved here.

use crate::error::{AppError, Result};
use objc2_foundation::NSAppleEventManager;
use objc2_service_management::{SMAppService, SMAppServiceStatus};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LoginItem {
    Off,
    On,
    /// The user has to allow it in System Settings.
    Approval,
}

pub fn status() -> LoginItem {
    match unsafe { SMAppService::mainAppService().status() } {
        SMAppServiceStatus::Enabled => LoginItem::On,
        SMAppServiceStatus::RequiresApproval => LoginItem::Approval,
        _ => LoginItem::Off,
    }
}

pub fn set(on: bool) -> Result<LoginItem> {
    // A loose binary, as in development, cannot be a login item.
    if !super::is_packaged() {
        return Err(AppError::new("not_packaged", ""));
    }
    let now = status();
    if on == (now != LoginItem::Off) {
        return Ok(now);
    }
    let service = unsafe { SMAppService::mainAppService() };
    let done = unsafe { if on { service.registerAndReturnError() } else { service.unregisterAndReturnError() } };
    match (done, status()) {
        // macOS reports an error while it waits for approval.
        (Err(error), LoginItem::Off) => Err(AppError::new("login_item", error.localizedDescription().to_string())),
        (_, now) => Ok(now),
    }
}

/// Whether macOS opened the app at login, and not the user. Only right while the app starts.
pub fn opened_at_login() -> bool {
    const PROPERTIES: u32 = u32::from_be_bytes(*b"prdt");
    const AT_LOGIN: u32 = u32::from_be_bytes(*b"lgit");
    let event = NSAppleEventManager::sharedAppleEventManager().currentAppleEvent();
    event.and_then(|event| event.paramDescriptorForKeyword(PROPERTIES)).is_some_and(|why| why.enumCodeValue() == AT_LOGIN)
}
