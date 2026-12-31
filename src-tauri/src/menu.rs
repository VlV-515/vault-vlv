//! The menu bar of macOS while the app is in front. What is not of the system goes to the
//! interface as an event. The icon in the menu bar uses the same actions.

use crate::settings::Language;
use crate::{MAIN, desk, show, watch};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter};

pub fn set(app: &AppHandle, language: Language) -> tauri::Result<()> {
    let t = |english: &'static str, spanish: &'static str| if language == Language::Spanish { spanish } else { english };
    let item = |id: &str, text: &str, keys: &str| MenuItem::with_id(app, id, text, true, Some(keys).filter(|k| !k.is_empty()));
    let line = || PredefinedMenuItem::separator(app);

    let main = Submenu::with_items(
        app,
        "Vault vlv",
        true,
        &[
            &item("about", t("About Vault vlv", "Acerca de Vault vlv"), "")?,
            &line()?,
            &item("settings", t("Settings…", "Ajustes…"), "Cmd+,")?,
            &item("lock", t("Lock", "Bloquear"), "Cmd+L")?,
            &line()?,
            &PredefinedMenuItem::hide(app, Some(t("Hide Vault vlv", "Ocultar Vault vlv")))?,
            &PredefinedMenuItem::hide_others(app, Some(t("Hide Others", "Ocultar otros")))?,
            &line()?,
            &item("quit", t("Quit Vault vlv", "Salir de Vault vlv"), "Cmd+Q")?,
        ],
    )?;
    let file = Submenu::with_items(
        app,
        t("File", "Archivo"),
        true,
        &[
            &item("new-item", t("New Item", "Elemento nuevo"), "Cmd+N")?,
            &item("new-folder", t("New Folder", "Carpeta nueva"), "Cmd+Shift+N")?,
            &line()?,
            &item("import", t("Import…", "Importar…"), "Cmd+Shift+I")?,
            &item("backup", t("Back Up…", "Respaldar…"), "Cmd+Shift+E")?,
            &line()?,
            &PredefinedMenuItem::close_window(app, Some(t("Close Window", "Cerrar ventana")))?,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        t("Edit", "Edición"),
        true,
        &[
            &PredefinedMenuItem::undo(app, Some(t("Undo", "Deshacer")))?,
            &PredefinedMenuItem::redo(app, Some(t("Redo", "Rehacer")))?,
            &line()?,
            &PredefinedMenuItem::cut(app, Some(t("Cut", "Cortar")))?,
            &PredefinedMenuItem::copy(app, Some(t("Copy", "Copiar")))?,
            &PredefinedMenuItem::paste(app, Some(t("Paste", "Pegar")))?,
            &PredefinedMenuItem::select_all(app, Some(t("Select All", "Seleccionar todo")))?,
            &line()?,
            &item("search", t("Search", "Buscar"), "Cmd+F")?,
        ],
    )?;
    let view = Submenu::with_items(
        app,
        t("View", "Visualización"),
        true,
        &[
            &item("generator", t("Generator", "Generador"), "Cmd+G")?,
            &item("report", t("Security Report", "Reporte de seguridad"), "Cmd+R")?,
            &line()?,
            &PredefinedMenuItem::fullscreen(app, Some(t("Full Screen", "Pantalla completa")))?,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        t("Window", "Ventana"),
        true,
        &[&PredefinedMenuItem::minimize(app, Some(t("Minimize", "Minimizar")))?],
    )?;
    app.set_menu(Menu::with_items(app, &[&main, &file, &edit, &view, &window])?)?;
    Ok(())
}

pub fn on_event(app: &AppHandle, id: &str) {
    match id {
        "lock" => watch::lock(app),
        "quit" => desk::ask_to_quit(app),
        _ => {
            show(app);
            let _ = app.emit_to(MAIN, "menu", id);
        }
    }
}
