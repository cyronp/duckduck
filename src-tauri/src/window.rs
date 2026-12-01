//! The duck widget: a transparent, always-on-top window that stands on the
//! taskbar (the bottom of the primary monitor's work area) and walks along it.
//!
//! It opens at startup and stays open. The page decides where the duck walks
//! and calls `move_to`; this module keeps the window on the taskbar and inside
//! the screen. It's compact (duck + chatbox) until the task panel is expanded,
//! and then grows upward, centred on the duck. The close button destroys it and
//! the tray icon brings it back where it was.

use std::sync::Mutex;
use std::time::Instant;

use serde::Serialize;
use tauri::{
    webview::PageLoadEvent, window::Color, AppHandle, Manager, PhysicalPosition, PhysicalSize,
    WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

pub const LABEL: &str = "mascot";
/// Logical sizes (width, height).
const COMPACT: (f64, f64) = (240.0, 250.0);
const EXPANDED: (f64, f64) = (360.0, 580.0);
/// Where the duck first appears: this far from the right edge, in logical px.
const START_RIGHT_MARGIN: f64 = 8.0;
/// Fully transparent: the page draws the duck and floating cards over the desktop.
/// On Windows an alpha of 0 is what makes the WebView2 layer transparent.
const BACKGROUND: Color = Color(0, 0, 0, 0);

#[derive(Default)]
pub struct WindowState {
    expanded: Mutex<bool>,
    /// Left edge of the compact widget within the work area, in logical px.
    /// `None` until first placed; kept across close/reopen.
    x: Mutex<Option<f64>>,
}

/// What the page needs to plan the duck's walk.
#[derive(Debug, Clone, Serialize)]
pub struct Stage {
    /// Work area width, in logical px.
    pub width: f64,
    /// Compact widget width, in logical px.
    pub widget_width: f64,
    /// Current left edge of the compact widget.
    pub x: f64,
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

/// Shows or hides the task panel by resizing the window, keeping it on the taskbar.
pub fn set_expanded(app: &AppHandle, expanded: bool) {
    *app.state::<WindowState>().expanded.lock().unwrap() = expanded;
    reanchor(app);
}

/// Moves the duck so the compact widget's left edge is at `x` (clamped to the
/// work area). Returns the x actually used.
pub fn move_to(app: &AppHandle, x: f64) -> f64 {
    *app.state::<WindowState>().x.lock().unwrap() = Some(x);
    reanchor(app);
    app.state::<WindowState>().x.lock().unwrap().unwrap_or(x)
}

pub fn stage(app: &AppHandle) -> Option<Stage> {
    let window = app.get_webview_window(LABEL)?;
    let monitor = window.primary_monitor().ok()??;
    let width = monitor.work_area().size.width as f64 / monitor.scale_factor();
    let x = app.state::<WindowState>().x.lock().unwrap().unwrap_or(0.0);
    Some(Stage {
        width,
        widget_width: COMPACT.0,
        x,
    })
}

/// Re-applies size and position. Called on every change and on each background
/// tick, so the widget follows taskbar and resolution changes.
pub fn reanchor(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    let state = app.state::<WindowState>();
    let expanded = *state.expanded.lock().unwrap();
    let mut x = state.x.lock().unwrap();
    match place(&window, expanded, *x) {
        Ok(placed) => *x = placed,
        Err(e) => eprintln!("failed to position the duck widget: {e}"),
    }
}

fn build(app: &AppHandle, focus: bool) -> tauri::Result<()> {
    let started = Instant::now();
    let builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title("Task Mascot")
        .inner_size(COMPACT.0, COMPACT.1)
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

    reanchor(app);
    window.show()?;
    if focus {
        window.set_focus()?;
    }
    Ok(())
}

/// Sizes the window and stands it on the bottom of the primary monitor's work
/// area. `x` is the compact widget's left edge (defaults to the right corner);
/// the expanded widget is centred on the same spot. Returns the clamped x.
fn place(window: &WebviewWindow, expanded: bool, x: Option<f64>) -> tauri::Result<Option<f64>> {
    let Some(monitor) = window.primary_monitor()? else {
        return Ok(x);
    };
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let area_width = area.size.width as f64 / scale;

    let max_x = (area_width - COMPACT.0).max(0.0);
    let x = x.unwrap_or(max_x - START_RIGHT_MARGIN).clamp(0.0, max_x);
    let (width, height) = if expanded { EXPANDED } else { COMPACT };
    let left = if expanded {
        (x + COMPACT.0 / 2.0 - width / 2.0).clamp(0.0, (area_width - width).max(0.0))
    } else {
        x
    };

    let size = PhysicalSize::new(
        (width * scale).round() as u32,
        (height * scale).round() as u32,
    );
    let position = PhysicalPosition::new(
        area.position.x + (left * scale).round() as i32,
        area.position.y + area.size.height as i32 - size.height as i32,
    );

    let current = window.outer_size()?;
    if current == size {
        // The common case: the duck taking a step.
        window.set_position(position)?;
    } else if size.height > current.height {
        // Order the two calls so the in-between frame never overlaps the
        // taskbar: when growing, move up first; when shrinking, resize first.
        window.set_position(position)?;
        window.set_size(size)?;
    } else {
        window.set_size(size)?;
        window.set_position(position)?;
    }
    Ok(Some(x))
}
