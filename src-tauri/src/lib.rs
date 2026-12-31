#![deny(unsafe_code)]

mod backup;
mod commands;
mod crypt;
#[cfg(debug_assertions)]
mod demo;
mod desk;
mod error;
mod files;
mod generate;
mod import;
mod macos;
mod menu;
mod model;
mod repeated;
mod report;
mod settings;
mod tray;
mod update;
mod vault;
mod watch;

use commands::Safe;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use tauri::{AppHandle, Manager, RunEvent, WindowEvent};
use tauri_plugin_global_shortcut::{Shortcut, ShortcutEvent, ShortcutState};

pub const MAIN: &str = "main";

/// Where the vault is, and whether it is fictional. `VAULT_DATA_DIR` is for tests. Development
/// builds do not start without it, so they can never open the real vault.
fn data_dir(app: &AppHandle) -> Result<(PathBuf, bool), Box<dyn std::error::Error>> {
    match std::env::var_os("VAULT_DATA_DIR") {
        Some(dir) if cfg!(debug_assertions) => Ok((dir.into(), true)),
        None if cfg!(debug_assertions) => Err("Set VAULT_DATA_DIR, or use npm run app".into()),
        _ => Ok((app.path().app_data_dir()?, false)),
    }
}

pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.unminimize().and_then(|()| window.show()).and_then(|()| window.set_focus());
    }
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle();
    let (dir, fictional) = data_dir(handle)?;
    let safe = Safe::new(dir, fictional);
    if fictional {
        macos::clipboard::use_private();
    }
    #[cfg(debug_assertions)]
    if std::env::var_os("VAULT_DEMO").is_some() {
        // A damaged one is for the interface to tell.
        let _ = safe.with(|vault| if vault.state() == vault::State::New { demo::fill(vault) } else { Ok(()) });
    }
    let settings = safe.settings();
    // Opened by macOS at login, the window waits until it is asked for.
    let quiet = macos::login_item::opened_at_login() && settings.menu_bar;
    app.manage(safe);
    app.manage(desk::Quiet(AtomicBool::new(quiet)));
    app.manage(desk::Leaving::default());
    app.manage(files::Waiting::default());
    app.manage(update::Updates::default());
    menu::set(handle, settings.language)?;
    tray::update(handle, &settings)?;
    if let (Some(keys), false) = (&settings.shortcut, fictional) {
        // Another app may have it. Settings is the place to choose another one.
        let _ = desk::set_shortcut(handle, None, Some(keys));
    }
    let leaving = handle.clone();
    macos::away::on_leave(move || watch::lock(&leaving));
    update::keep_looking(handle.clone());
    Ok(())
}

/// The windows only show the app. Pages open in the browser, and nothing can take their place.
fn stay_here() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    let own = |url: &tauri::Url| url.scheme() == "tauri" || cfg!(debug_assertions) && url.port() == Some(1480);
    tauri::plugin::Builder::new("stay-here").on_navigation(move |_, url| own(url)).build()
}

pub fn run() {
    macos::keep_plain_signs();
    let mut builder = tauri::Builder::default();
    // Tests run beside the real app.
    if !cfg!(debug_assertions) {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)));
    }
    let on_keys = |app: &AppHandle, _: &Shortcut, event: ShortcutEvent| {
        if event.state() == ShortcutState::Pressed {
            desk::toggle_quick(app, None);
        }
    };
    let app = builder
        .plugin(stay_here())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_nspanel::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(on_keys).build())
        .setup(setup)
        .on_menu_event(|app, event| menu::on_event(app, event.id().as_ref()))
        .on_window_event(|window, event| {
            // As in other Mac apps, closing the window does not quit.
            if let WindowEvent::CloseRequested { api, .. } = event
                && window.label() == MAIN
            {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::vault_state,
            commands::create_vault,
            commands::unlock,
            commands::lock_now,
            commands::touch,
            commands::change_password,
            commands::view,
            commands::show_item,
            commands::confirm,
            commands::secret,
            commands::copy,
            commands::copy_text,
            commands::edit_item,
            commands::save_item,
            commands::keep_draft,
            commands::draft,
            commands::set_favorite,
            commands::move_items,
            commands::delete_items,
            commands::restore_items,
            commands::erase_items,
            commands::save_folder,
            commands::delete_folder,
            commands::generate,
            commands::strength,
            commands::security_report,
            commands::open_site,
            commands::open_page,
            files::choose_csv,
            files::import_csv,
            files::trash_csv,
            files::forget_csv,
            files::export_backup,
            files::choose_backup,
            files::open_backup,
            files::merge_backup,
            files::adopt_backup,
            files::forget_backup,
            files::start_over,
            files::add_file,
            files::save_file,
            files::remove_file,
            desk::ready,
            desk::settings,
            desk::save_settings,
            desk::welcome,
            desk::quick_ready,
            desk::hide_quick,
            desk::open_in_main,
            desk::quick_use,
            desk::is_trusted,
            desk::ask_for_trust,
            desk::login_status,
            desk::set_login,
            desk::leaving,
            desk::quit,
            desk::restart,
            update::update_status,
            update::check_update,
            update::install_update,
            #[cfg(debug_assertions)]
            desk::test_report,
            #[cfg(debug_assertions)]
            desk::test_quick,
            #[cfg(debug_assertions)]
            desk::test_clipboard,
        ])
        .build(tauri::generate_context!())
        .expect("failed to start the app");
    app.run(|app, event| match event {
        // A click on the Dock, or opening the app again.
        RunEvent::Reopen { .. } => show(app),
        RunEvent::Exit => macos::clipboard::clear_now(),
        _ => {}
    });
}
