//! The mascot window only exists while it's open: it is built on demand and
//! destroyed when it loses focus, so no webview runs in the background.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{
    webview::PageLoadEvent, window::Color, AppHandle, Manager, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_positioner::{Position, WindowExt};

pub const LABEL: &str = "mascot";
const SIZE: (f64, f64) = (360.0, 520.0);
/// Fully transparent: the page draws floating cards and the duck over the desktop.
/// On Windows an alpha of 0 is what makes the WebView2 layer transparent.
const BACKGROUND: Color = Color(0, 0, 0, 0);

/// Clicking the tray icon while the window is open first blurs (and closes) the
/// window, then delivers the click. Clicks this soon after a blur-close are
/// treated as "close", not "open again".
const REOPEN_GUARD: Duration = Duration::from_millis(400);
/// Focus can blip during e.g. native picker popups; only close if it stays lost.
const BLUR_DEBOUNCE: Duration = Duration::from_millis(150);

#[derive(Default)]
pub struct WindowState {
    closed_at: Mutex<Option<Instant>>,
}

/// Tray left-click: close the window if it's open, otherwise open it.
pub fn toggle(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        close(app, &window);
        return;
    }
    let closed_at = *app.state::<WindowState>().closed_at.lock().unwrap();
    if closed_at.is_some_and(|t| t.elapsed() < REOPEN_GUARD) {
        return;
    }
    open(app);
}

/// Opens (or focuses) the mascot window next to the tray icon.
pub fn open(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.set_focus();
        return;
    }
    if let Err(e) = build(app) {
        eprintln!("failed to open the mascot window: {e}");
    }
}

fn build(app: &AppHandle) -> tauri::Result<()> {
    let started = Instant::now();
    let builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title("Task Mascot")
        .inner_size(SIZE.0, SIZE.1)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .transparent(true)
        // An undecorated window with a shadow gets a 1px border and rounded corners.
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .background_color(BACKGROUND)
        .visible(false)
        .on_page_load(move |_, payload| {
            if payload.event() == PageLoadEvent::Finished {
                eprintln!(
                    "mascot window ready in {} ms",
                    started.elapsed().as_millis()
                );
            }
        });
    // Avoids a white flash before the webview paints a transparent window.
    #[cfg(windows)]
    let builder = builder.no_redirection_bitmap(true);
    let window = builder.build()?;

    // `TrayCenter` sits above the icon (below it if there's no room) and the
    // constrained move keeps the window on screen.
    if window
        .move_window_constrained(Position::TrayCenter)
        .is_err()
    {
        let _ = window.move_window(Position::BottomRight);
    }
    window.show()?;
    window.set_focus()?;

    let app_handle = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Focused(false) = event {
            let app = app_handle.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(BLUR_DEBOUNCE).await;
                if let Some(window) = app.get_webview_window(LABEL) {
                    if !window.is_focused().unwrap_or(false) {
                        close(&app, &window);
                    }
                }
            });
        }
    });
    Ok(())
}

fn close(app: &AppHandle, window: &WebviewWindow) {
    *app.state::<WindowState>().closed_at.lock().unwrap() = Some(Instant::now());
    let _ = window.destroy();
}
