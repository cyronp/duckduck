//! The duck widget: a transparent, always-on-top window that stands on the
//! taskbar (the bottom of the primary monitor's work area) and walks along it.
//!
//! It opens at startup and stays open. The page decides where the duck walks
//! and calls `move_to`; this module keeps the window on the taskbar and inside
//! the screen. While the duck is dragged (and as it falls back down), the page
//! calls `drag_to`, which also lifts the window off the taskbar.
//!
//! The window never changes size: growing a WebView2 window upward shows its
//! old frame at the new top for a moment, which made the duck and chatbox
//! blink. The task panel is a second window (`tasks`) that shows just
//! above the duck in place of the chatbox (the page hides the chatbox while the
//! panel is open), centred on the duck. It's built on the first click on
//! **Tasks**, shown once its page has loaded, and only shown and hidden after
//! that, so later clicks open it instantly. Until then it costs no WebView2
//! renderer. The close button destroys both; the tray icon brings the duck
//! back where it was.
//!
//! After a while without interaction the duck naps: the page plays it ducking
//! under the taskbar and calls `go_away`, which hides the window (a hidden
//! window takes no clicks, unlike a transparent one). It stays loaded, so a
//! reminder or the tray brings it back at once through `come_back`.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{
    webview::PageLoadEvent, window::Color, AppHandle, Emitter, Manager, PhysicalPosition,
    PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

pub const LABEL: &str = "mascot";
pub const PANEL_LABEL: &str = "tasks";
/// Emitted to the duck page when it comes back from a nap.
pub const DUCK_RETURNED: &str = "duck-returned";
/// Logical sizes (width, height). The duck widget is tall enough for the
/// biggest chatbox: four lines of speech over a footer wrapped onto two rows.
const COMPACT: (f64, f64) = (220.0, 232.0);
const PANEL: (f64, f64) = (360.0, 420.0);
/// Space between the panel window's bottom edge and the top of the duck.
const PANEL_GAP: f64 = 8.0;
/// Where the duck first appears: this far from the right edge, in logical px.
const START_RIGHT_MARGIN: f64 = 8.0;
/// Fully transparent: the page draws the duck and floating cards over the desktop.
/// On Windows an alpha of 0 is what makes the WebView2 layer transparent.
const BACKGROUND: Color = Color(0, 0, 0, 0);

#[derive(Default)]
pub struct WindowState {
    /// Left edge of the duck widget within the work area, in logical px.
    /// `None` until first placed; kept across close/reopen.
    x: Mutex<Option<f64>>,
    /// How far above the taskbar the widget hangs, in logical px: 0 when the
    /// duck stands on it, more while it's dragged around or falling back.
    lift: Mutex<f64>,
    /// While the task panel is open: the top of the duck within the duck
    /// widget, in logical px. The panel stands on it.
    panel: Mutex<Option<f64>>,
    /// Whether the panel window's page has loaded, so it can be shown.
    panel_ready: Mutex<bool>,
    /// The primary monitor's work area and when it was read. The duck steps
    /// 10–20 times a second; this spares each step a monitor query.
    area: Mutex<Option<(WorkArea, Instant)>>,
    /// Whether the duck is napping: its window hidden until it comes back.
    away: Mutex<bool>,
}

/// Where the duck is, which decides how a reminder reaches you.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    /// On the taskbar: it says the reminder.
    Visible,
    /// Napping: it comes back to say it.
    Away,
    /// Closed by you: a Windows notification instead.
    Closed,
}

/// How long a read work area is trusted while the duck walks. A taskbar or
/// resolution change shows up within this long.
const AREA_TTL: Duration = Duration::from_secs(2);

/// What the page needs to plan the duck's walk.
#[derive(Debug, Clone, Serialize)]
pub struct Stage {
    /// Work area width, in logical px.
    pub width: f64,
    /// Duck widget width, in logical px.
    pub widget_width: f64,
    /// Current left edge of the duck widget.
    pub x: f64,
    /// Current height above the taskbar.
    pub lift: f64,
}

/// Where the duck widget is after a move, clamped to the work area.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Placed {
    pub x: f64,
    pub lift: f64,
}

/// Tray left-click: wake the duck if it's napping, close it if it's out,
/// otherwise open it.
pub fn toggle(app: &AppHandle) {
    match app.get_webview_window(LABEL) {
        Some(_) if is_away(app) => {
            come_back(app);
        }
        Some(window) => close(&window),
        None => open(app, true),
    }
}

/// Opens the widget (or focuses it if it's already open, or wakes it).
pub fn open(app: &AppHandle, focus: bool) {
    if come_back(app) {
        return;
    }
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.show();
        if focus {
            let _ = window.set_focus();
        }
        return;
    }
    // A duck closed mid-air comes back standing on the taskbar.
    *app.state::<WindowState>().lift.lock().unwrap() = 0.0;
    *app.state::<WindowState>().away.lock().unwrap() = false;
    if let Err(e) = build(app, focus) {
        eprintln!("failed to open the duck widget: {e}");
    }
}

/// Closes the duck and its task panel.
pub fn close(window: &WebviewWindow) {
    let app = window.app_handle();
    *app.state::<WindowState>().away.lock().unwrap() = false;
    close_panel(app);
    if let Some(panel) = app.get_webview_window(PANEL_LABEL) {
        let _ = panel.destroy();
    }
    let _ = window.destroy();
}

pub fn presence(app: &AppHandle) -> Presence {
    if app.get_webview_window(LABEL).is_none() {
        Presence::Closed
    } else if is_away(app) {
        Presence::Away
    } else {
        Presence::Visible
    }
}

fn is_away(app: &AppHandle) -> bool {
    *app.state::<WindowState>().away.lock().unwrap()
}

/// Hides the duck for a nap, once the page has played it ducking under the
/// taskbar. Refused (false) while the task panel is open.
pub fn go_away(app: &AppHandle) -> bool {
    let state = app.state::<WindowState>();
    if state.panel.lock().unwrap().is_some() {
        return false;
    }
    let Some(window) = app.get_webview_window(LABEL) else {
        return false;
    };
    if let Err(e) = window.hide() {
        eprintln!("failed to hide the duck: {e}");
        return false;
    }
    *state.away.lock().unwrap() = true;
    true
}

/// Brings a napping duck back where it was, without taking focus, and tells
/// the page so it pops up from the taskbar. False if it wasn't napping.
pub fn come_back(app: &AppHandle) -> bool {
    let Some(window) = app.get_webview_window(LABEL) else {
        return false;
    };
    let state = app.state::<WindowState>();
    if !std::mem::replace(&mut *state.away.lock().unwrap(), false) {
        return false;
    }
    reanchor(app);
    // The window still shows the duck under the taskbar, as it left: show it,
    // then let the page pop the duck up.
    if let Err(e) = show_inactive(&window) {
        eprintln!("failed to show the duck: {e}");
    }
    let _ = window.emit(DUCK_RETURNED, ());
    true
}

/// Shows a window without activating it: a duck coming back with a reminder
/// mustn't take the keyboard from what you're typing in.
fn show_inactive(window: &WebviewWindow) -> tauri::Result<()> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWNOACTIVATE};
        let hwnd = window.hwnd()?;
        // SAFETY: a live window handle of this process, from Tauri.
        unsafe { ShowWindow(hwnd.0 as _, SW_SHOWNOACTIVATE) };
        Ok(())
    }
    #[cfg(not(windows))]
    window.show()
}

/// Opens the task panel above the duck, whose top is `anchor_top` logical px
/// below the top of the duck widget. Focuses it if it's already open.
///
/// The first time, it builds the panel and leaves showing it to the page
/// load: showing a webview before its page has loaded would flash it empty.
pub fn open_panel(app: &AppHandle, anchor_top: f64) {
    let state = app.state::<WindowState>();
    *state.panel.lock().unwrap() = Some(anchor_top);
    if app.get_webview_window(PANEL_LABEL).is_none() {
        *state.panel_ready.lock().unwrap() = false;
        if let Err(e) = build_panel(app) {
            eprintln!("failed to build the task panel: {e}");
            *state.panel.lock().unwrap() = None;
            let _ = app.emit("panel-changed", false);
            return;
        }
    }
    let ready = *state.panel_ready.lock().unwrap();
    if ready {
        show_panel(app);
    }
}

/// Places the loaded panel above the duck and shows it.
fn show_panel(app: &AppHandle) {
    let Some(panel) = app.get_webview_window(PANEL_LABEL) else {
        return;
    };
    // Place it while it's still hidden, so it never shows up in the wrong spot.
    reanchor(app);
    let _ = panel.show();
    let _ = panel.set_focus();
    let _ = app.emit("panel-changed", true);
}

/// Hides the task panel, if it's open. The window stays loaded for next time.
pub fn close_panel(app: &AppHandle) {
    *app.state::<WindowState>().panel.lock().unwrap() = None;
    if let Some(panel) = app.get_webview_window(PANEL_LABEL) {
        let _ = panel.hide();
    }
    let _ = app.emit("panel-changed", false);
}

/// Moves the duck so the widget's left edge is at `x` (clamped to the work
/// area). Returns the x actually used.
pub fn move_to(app: &AppHandle, x: f64) -> f64 {
    *app.state::<WindowState>().x.lock().unwrap() = Some(x);
    anchor(app, false);
    app.state::<WindowState>().x.lock().unwrap().unwrap_or(x)
}

/// Moves the duck anywhere over the work area: left edge at `x`, `lift`
/// logical px above the taskbar. Returns where it ended up after clamping.
pub fn drag_to(app: &AppHandle, x: f64, lift: f64) -> Placed {
    {
        let state = app.state::<WindowState>();
        *state.x.lock().unwrap() = Some(x);
        *state.lift.lock().unwrap() = lift.max(0.0);
    }
    anchor(app, false);
    let state = app.state::<WindowState>();
    let x = state.x.lock().unwrap().unwrap_or(x);
    let lift = *state.lift.lock().unwrap();
    Placed { x, lift }
}

pub fn stage(app: &AppHandle) -> Option<Stage> {
    let window = app.get_webview_window(LABEL)?;
    let monitor = window.primary_monitor().ok()??;
    let width = monitor.work_area().size.width as f64 / monitor.scale_factor();
    let state = app.state::<WindowState>();
    let x = state.x.lock().unwrap().unwrap_or(0.0);
    let lift = *state.lift.lock().unwrap();
    Some(Stage {
        width,
        widget_width: COMPACT.0,
        x,
        lift,
    })
}

/// Re-reads the work area and re-applies size and position of the duck and
/// the panel. Called when they open and on each background tick, so both
/// follow taskbar and resolution changes.
pub fn reanchor(app: &AppHandle) {
    anchor(app, true);
}

/// Places the duck and the panel. A step of the walk or a drag passes
/// `fresh: false` and reuses a work area read in the last `AREA_TTL`.
fn anchor(app: &AppHandle, fresh: bool) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    let (area, reread) = match work_area(app, &window, fresh) {
        Ok(Some(found)) => found,
        Ok(None) => return,
        Err(e) => {
            eprintln!("failed to read the work area: {e}");
            return;
        }
    };
    let state = app.state::<WindowState>();
    let (x, lift) = {
        let mut x = state.x.lock().unwrap();
        let mut lift = state.lift.lock().unwrap();
        match place(&window, area, reread, *x, *lift) {
            Ok((placed_x, placed_lift)) => {
                *x = Some(placed_x);
                *lift = placed_lift;
            }
            Err(e) => eprintln!("failed to position the duck widget: {e}"),
        }
        (*x, *lift)
    };
    let anchor_top = *state.panel.lock().unwrap();
    if let (Some(x), Some(anchor_top), Some(panel)) =
        (x, anchor_top, app.get_webview_window(PANEL_LABEL))
    {
        if let Err(e) = place_panel(&panel, area, reread, x, lift, anchor_top) {
            eprintln!("failed to position the task panel: {e}");
        }
    }
}

/// A transparent, undecorated, always-on-top window showing the page. The page
/// picks what to render from the window's label.
fn builder<'a>(
    app: &'a AppHandle,
    label: &str,
    title: &str,
    (width, height): (f64, f64),
    focus: bool,
) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::default())
        .title(title)
        .inner_size(width, height)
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
        .visible(false);
    // Avoids a white flash before the webview paints a transparent window.
    #[cfg(windows)]
    let builder = builder.no_redirection_bitmap(true);
    builder
}

fn build(app: &AppHandle, focus: bool) -> tauri::Result<()> {
    let started = Instant::now();
    let window = builder(app, LABEL, "Duck Duck", COMPACT, focus)
        .on_page_load(move |_, payload| {
            if payload.event() == PageLoadEvent::Finished {
                eprintln!("duck widget ready in {} ms", started.elapsed().as_millis());
            }
        })
        .build()?;

    reanchor(app);
    window.show()?;
    if focus {
        window.set_focus()?;
    }
    Ok(())
}

/// Builds the task panel hidden. It shows itself once its page has loaded,
/// unless it was closed in the meantime; after that `open_panel` shows it.
fn build_panel(app: &AppHandle) -> tauri::Result<()> {
    builder(app, PANEL_LABEL, "Tasks", PANEL, false)
        .on_page_load(|window, payload| {
            if payload.event() != PageLoadEvent::Finished {
                return;
            }
            let app = window.app_handle();
            let state = app.state::<WindowState>();
            *state.panel_ready.lock().unwrap() = true;
            let wanted = state.panel.lock().unwrap().is_some();
            if wanted {
                show_panel(app);
            }
        })
        .build()?;
    Ok(())
}

/// The primary monitor's work area (origin and size, physical px) and its scale factor.
type WorkArea = (PhysicalPosition<i32>, PhysicalSize<u32>, f64);

/// The primary monitor's work area, and whether it was just read (`true`)
/// rather than taken from the last `AREA_TTL` (`false`). `fresh` always reads it.
fn work_area(
    app: &AppHandle,
    window: &WebviewWindow,
    fresh: bool,
) -> tauri::Result<Option<(WorkArea, bool)>> {
    let state = app.state::<WindowState>();
    let cached = *state.area.lock().unwrap();
    if let (false, Some((area, read_at))) = (fresh, cached) {
        if read_at.elapsed() < AREA_TTL {
            return Ok(Some((area, false)));
        }
    }
    let area = window.primary_monitor()?.map(|monitor| {
        let area = monitor.work_area();
        (area.position, area.size, monitor.scale_factor())
    });
    *state.area.lock().unwrap() = area.map(|area| (area, Instant::now()));
    Ok(area.map(|area| (area, true)))
}

/// A logical size in physical px.
fn physical((width, height): (f64, f64), scale: f64) -> PhysicalSize<u32> {
    PhysicalSize::new(
        (width * scale).round() as u32,
        (height * scale).round() as u32,
    )
}

/// Moves the window. With `check_size` (a freshly read work area, which may
/// have a new scale factor) it first resizes it if its size changed.
fn apply(
    window: &WebviewWindow,
    size: PhysicalSize<u32>,
    position: PhysicalPosition<i32>,
    check_size: bool,
) -> tauri::Result<()> {
    if check_size && window.outer_size()? != size {
        window.set_size(size)?;
    }
    window.set_position(position)
}

/// Stands the duck widget on the bottom of the work area, or `lift` logical
/// px above it. `x` is its left edge (defaults to the right corner). Returns
/// the clamped x and lift.
fn place(
    window: &WebviewWindow,
    (origin, area, scale): WorkArea,
    check_size: bool,
    x: Option<f64>,
    lift: f64,
) -> tauri::Result<(f64, f64)> {
    let area_width = area.width as f64 / scale;
    let max_x = (area_width - COMPACT.0).max(0.0);
    let x = x.unwrap_or(max_x - START_RIGHT_MARGIN).clamp(0.0, max_x);
    let max_lift = (area.height as f64 / scale - COMPACT.1).max(0.0);
    let lift = lift.clamp(0.0, max_lift);

    let size = physical(COMPACT, scale);
    let position = PhysicalPosition::new(
        origin.x + (x * scale).round() as i32,
        origin.y + area.height as i32 - size.height as i32 - (lift * scale).round() as i32,
    );
    apply(window, size, position, check_size)?;
    Ok((x, lift))
}

/// Puts the panel's bottom edge just above the duck of the duck widget at
/// `x` and `lift`, centred on it and kept inside the work area.
fn place_panel(
    panel: &WebviewWindow,
    (origin, area, scale): WorkArea,
    check_size: bool,
    x: f64,
    lift: f64,
    anchor_top: f64,
) -> tauri::Result<()> {
    let area_width = area.width as f64 / scale;
    let left = (x + COMPACT.0 / 2.0 - PANEL.0 / 2.0).clamp(0.0, (area_width - PANEL.0).max(0.0));

    let size = physical(PANEL, scale);
    let duck_top = origin.y + area.height as i32
        - physical(COMPACT, scale).height as i32
        - (lift * scale).round() as i32;
    let bottom = duck_top + ((anchor_top - PANEL_GAP) * scale).round() as i32;
    let position = PhysicalPosition::new(
        origin.x + (left * scale).round() as i32,
        (bottom - size.height as i32).max(origin.y),
    );
    apply(panel, size, position, check_size)
}
