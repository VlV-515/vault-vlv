//! The icon in the menu bar. A click opens the quick panel, and the other button a menu that
//! shares the actions of the menu of the app.

use crate::error::Result;
use crate::settings::{Language, Settings};
use crate::{desk, update};
use tauri::AppHandle;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

const ID: &str = "main";

/// Adds, changes or removes the icon to match the settings. Must run on the main thread.
pub fn update(app: &AppHandle, settings: &Settings) -> Result<()> {
    if !settings.menu_bar {
        app.remove_tray_by_id(ID);
        return Ok(());
    }
    let t = |english: &str, spanish: &str| (if settings.language == Language::Spanish { spanish } else { english }).to_owned();
    let item = |id: &str, text: String| MenuItemBuilder::with_id(id, text).build(app);
    let mut menu = MenuBuilder::new(app)
        .item(&item("open", t("Open Vault vlv", "Abrir Vault vlv"))?)
        .item(&item("lock", t("Lock", "Bloquear"))?)
        .separator();
    if let Some(version) = update::version(app) {
        menu = menu.item(&item("updates", t(&format!("Update to {version}…"), &format!("Actualizar a {version}…")))?);
    }
    let menu = menu
        .item(&item("settings", t("Settings…", "Ajustes…"))?)
        .item(&item("quit", t("Quit Vault vlv", "Salir de Vault vlv"))?)
        .build()?;
    match app.tray_by_id(ID) {
        Some(tray) => tray.set_menu(Some(menu))?,
        None => {
            let icon = tauri::include_image!("icons/tray.png");
            let click = |tray: &tauri::tray::TrayIcon, event: TrayIconEvent| {
                if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, rect, .. } = event {
                    desk::toggle_quick(tray.app_handle(), Some(rect));
                }
            };
            TrayIconBuilder::with_id(ID)
                .icon_templated(icon)
                .tooltip("Vault vlv")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(click)
                .build(app)?;
        }
    }
    Ok(())
}
