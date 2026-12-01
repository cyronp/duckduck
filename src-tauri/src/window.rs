//! The duck widget: a transparent, always-on-top window anchored to the
//! bottom-right corner of the work area, so it sits right on the taskbar.
//!
//! It opens at startup and stays open. It's compact (duck + speech bubble) until
//! the task panel is expanded, and then grows upward. The close button destroys
//! it, and the tray icon brings it back.

use std::sync::Mutex;
use std::time::Instant;

use tauri::{
    webview::PageLoadEvent, window::Color, AppHandle, Manager, PhysicalPosition, PhysicalSize,
    WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

pub const LABEL: &str = "mascot";
const WIDTH: f64 = 360.0;
const COMPACT_HEIGHT: f64 = 190.0;
const EXPANDED_HEIGHT: f64 = 540.0;
/// Gap between the widget and the right edge of the screen, in logical pixels.
const RIGHT_MARGIN: f64 = 8.0;
/// Fully transparent: the page draws the duck and floating cards over the desktop.
/// On Windows an alpha of 0 is what makes the WebView2 layer transparent.
const BACKGROUND: Color = Color(0, 0, 0, 0);

#[derive(Default)]
pub struct WindowState {
    expanded: Mutex<bool>,
}

/// Tray left-click: close the widget if it's open, otherwise open it.
pub fn toggle(app: &AppHandle) {
    match app.get_webview_window(LABEL) {
        Some(window) => close(&window),
        None => open(app, true),
    }
}

/// Opens the widget (or focuses it if it's already open). Starts compact.
pub fn open(app: &AppHandle, focus: bool) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.show();
        if focus {
            let _ = window.set_focus();
        }
        return;
    }
    *app.state::<WindowState>().expanded.lock().unwrap() = false;
    if let Err(e) = build(app, focus) {
        eprintln!("failed to open the duck widget: {e}");
    }
}

pub fn close(window: &WebviewWindow) {
    let _ = window.destroy();
}

/// Shows or hides the task panel by resizing the window, keeping it anchored.
pub fn set_expanded(app: &AppHandle, expanded: bool) {
    *app.state::<WindowState>().expanded.lock().unwrap() = expanded;
    reanchor(app);
}

/// Re-applies size and position. Called on changes and on every background
/// tick, so the widget follows taskbar and resolution changes.
pub fn reanchor(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let expanded = *app.state::<WindowState>().expanded.lock().unwrap();
        let height = if expanded {
            EXPANDED_HEIGHT
        } else {
            COMPACT_HEIGHT
        };
        if let Err(e) = anchor(&window, height) {
            eprintln!("failed to position the duck widget: {e}");
        }
    }
}

fn build(app: &AppHandle, focus: bool) -> tauri::Result<()> {
    let started = Instant::now();
    let builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title("Task Mascot")
        .inner_size(WIDTH, COMPACT_HEIGHT)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .transparent(true)
        // An undecorated window with a shadow gets a 1px border and rounded corners.
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(focus)
        .background_color(BACKGROUND)
        .visible(false)
        .on_page_load(move |_, payload| {
            if payload.event() == PageLoadEvent::Finished {
                eprintln!("duck widget ready in {} ms", started.elapsed().as_millis());
            }
        });
    // Avoids a white flash before the webview paints a transparent window.
    #[cfg(windows)]
    let builder = builder.no_redirection_bitmap(true);
    let window = builder.build()?;

    anchor(&window, COMPACT_HEIGHT)?;
    window.show()?;
    if focus {
        window.set_focus()?;
    }
    Ok(())
}

/// Sizes the window and puts its bottom-right corner on the bottom-right of the
/// primary monitor's work area (the screen minus the taskbar).
fn anchor(window: &WebviewWindow, height: f64) -> tauri::Result<()> {
    let Some(monitor) = window.primary_monitor()? else {
        return Ok(());
    };
    let scale = monitor.scale_factor();
    let size = PhysicalSize::new(
        (WIDTH * scale).round() as u32,
        (height * scale).round() as u32,
    );
    let area = monitor.work_area();
    let x = area.position.x + area.size.width as i32
        - size.width as i32
        - (RIGHT_MARGIN * scale).round() as i32;
    let y = area.position.y + area.size.height as i32 - size.height as i32;

    // Order the two calls so the in-between frame never overlaps the taskbar:
    // when growing, move up first; when shrinking, resize first.
    if size.height > window.outer_size()?.height {
        window.set_position(PhysicalPosition::new(x, y))?;
        window.set_size(size)?;
    } else {
        window.set_size(size)?;
        window.set_position(PhysicalPosition::new(x, y))?;
    }
    Ok(())
}
