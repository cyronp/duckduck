//! The first-run window: a centered card that introduces the duck, lets you
//! pick how the task list looks and connect Notion (or skip). The duck widget
//! only shows once it's finished. Finishing, or closing the window, saves that
//! it was seen, so it shows once.

use tauri::{window::Color, AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use crate::state::AppState;
use crate::window;

pub const LABEL: &str = "onboarding";
const KEY_DONE: &str = "app.onboarded";
/// Logical size (width, height).
const SIZE: (f64, f64) = (520.0, 600.0);
/// The card's paper color, painted before the page loads so it never flashes white.
const PAPER: Color = Color(0xff, 0xfa, 0xf0, 0xff);

/// Whether the onboarding still has to be shown.
pub fn needed(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    let repo = state.repo.lock().unwrap();
    !matches!(repo.setting(KEY_DONE), Ok(Some(_)))
}

/// Opens the onboarding window, centered on the screen.
pub fn open(app: &AppHandle) -> tauri::Result<()> {
    if let Some(existing) = app.get_webview_window(LABEL) {
        return existing.set_focus();
    }
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title("Duck Duck")
        .inner_size(SIZE.0, SIZE.1)
        .resizable(false)
        .maximizable(false)
        .decorations(false)
        .center()
        .background_color(PAPER)
        .focused(true)
        .build()?;
    // Closed some other way (Alt+F4): don't ask again, and bring the duck out.
    let handle = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { .. } = event {
            mark_done(&handle);
            window::open(&handle, true);
        }
    });
    Ok(())
}

/// Saves that the onboarding was seen, closes it and shows the duck.
pub fn finish(app: &AppHandle) {
    mark_done(app);
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.destroy();
    }
    window::open(app, true);
}

fn mark_done(app: &AppHandle) {
    let state = app.state::<AppState>();
    let saved = state.repo.lock().unwrap().set_setting(KEY_DONE, "1");
    if let Err(e) = saved {
        eprintln!("can't save that the onboarding was seen: {e}");
    }
}
