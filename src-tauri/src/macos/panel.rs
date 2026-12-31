//! The quick panel: over any app, to find something and copy it. It takes the keyboard without
//! activating Vault vlv, so the app where the user was stays in front.

use std::sync::{Mutex, PoisonError};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, Rect, WebviewUrl, WebviewWindow};
use tauri_nspanel::{CollectionBehavior, ManagerExt, PanelBuilder, PanelLevel, StyleMask};

pub const LABEL: &str = "quick";
const WIDTH: f64 = 400.0;
const HEIGHT: f64 = 440.0;

/// Apart, because the macro brings its own imports.
mod class {
    tauri_nspanel::tauri_panel! {
        panel!(QuickPanel {
            config: {
                can_become_key_window: true,
                can_become_main_window: false,
                is_floating_panel: true
            }
        })
    }
}
use class::QuickPanel;

/// Must run on the main thread.
fn build(app: &AppHandle) -> tauri::Result<()> {
    PanelBuilder::<_, QuickPanel>::new(app, LABEL)
        .url(WebviewUrl::App("index.html?quick".into()))
        .title("Vault vlv")
        .level(PanelLevel::Floating)
        .style_mask(StyleMask::empty().borderless().nonactivating_panel())
        .collection_behavior(CollectionBehavior::new().can_join_all_spaces().full_screen_auxiliary())
        .hides_on_deactivate(false)
        .released_when_closed(false)
        .has_shadow(true)
        .transparent(true)
        .no_activate(true)
        .with_window(|window| {
            let window = window.decorations(false).transparent(true).visible(false).resizable(false);
            window.accept_first_mouse(true).inner_size(WIDTH, HEIGHT).center()
        })
        .build()?;
    Ok(())
}

pub fn is_visible(app: &AppHandle) -> bool {
    app.get_webview_panel(LABEL).is_ok_and(|panel| panel.is_visible())
}

/// Where to show it when it is drawn.
static WAITING: Mutex<Option<Option<Rect>>> = Mutex::new(None);

/// Built the first time it is used, and then it waits for `ready`: macOS would hide it again while
/// it is being made. Must run on the main thread.
pub fn show(app: &AppHandle, under: Option<Rect>) {
    if app.get_webview_window(LABEL).is_none() {
        *WAITING.lock().unwrap_or_else(PoisonError::into_inner) = Some(under);
        let _ = build(app);
        return;
    }
    let (Ok(panel), Some(window)) = (app.get_webview_panel(LABEL), app.get_webview_window(LABEL)) else { return };
    let _ = place(app, &window, under);
    panel.show_and_make_key();
    let _ = app.emit_to(LABEL, "quick-shown", ());
}

/// The interface of the panel is drawn. Must run on the main thread.
pub fn ready(app: &AppHandle) {
    let waiting = WAITING.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(under) = waiting {
        show(app, under);
    }
}

/// Under the icon, or a third down the screen where the pointer is.
fn place(app: &AppHandle, window: &WebviewWindow, under: Option<Rect>) -> tauri::Result<()> {
    let at = match under {
        Some(rect) => rect.position.to_physical::<f64>(1.0),
        None => app.cursor_position()?,
    };
    let Some(screen) = app.monitor_from_point(at.x, at.y)?.or(app.primary_monitor()?) else { return Ok(()) };
    let scale = screen.scale_factor();
    let (left, top) = (f64::from(screen.position().x), f64::from(screen.position().y));
    let (width, height) = (f64::from(screen.size().width), f64::from(screen.size().height));
    let (own_width, own_height) = (WIDTH * scale, HEIGHT * scale);
    let (x, y) = match under {
        Some(rect) => {
            let icon = rect.size.to_physical::<f64>(1.0);
            (at.x + icon.width / 2.0 - own_width / 2.0, at.y + icon.height + 6.0 * scale)
        }
        None => (left + (width - own_width) / 2.0, top + (height - own_height) / 3.0),
    };
    let margin = 8.0 * scale;
    window.set_position(PhysicalPosition::new(x.clamp(left + margin, (left + width - own_width - margin).max(left + margin)), y))
}

/// Must run on the main thread.
pub fn hide(app: &AppHandle) {
    if let Ok(panel) = app.get_webview_panel(LABEL) {
        panel.hide();
    }
}
