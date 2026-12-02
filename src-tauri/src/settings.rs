//! App settings shown on the panel's settings page: the language and the task
//! list's view (kept in the settings table) and opening at login (kept by the
//! OS, through the autostart plugin). Notion has its own module.

use mascot_core::{Lang, TaskRepo};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;

use crate::state::{refresh, AppState};
use crate::tray;

const KEY_LANGUAGE: &str = "app.language";
const KEY_TASK_VIEW: &str = "panel.task_view";

/// How the task panel lays out the list. The first is the default.
pub const TASK_VIEWS: [&str; 3] = ["grouped", "filters", "agenda"];

/// Emitted with the [`Settings`] whenever one changes, so both windows follow.
pub const SETTINGS_CHANGED: &str = "settings-changed";

#[derive(Debug, Clone, Serialize)]
pub struct Settings {
    /// A [`Lang`] code: `en` or `pt-BR`.
    pub language: &'static str,
    /// Whether the app opens when you sign in.
    pub autostart: bool,
    /// One of [`TASK_VIEWS`].
    pub task_view: &'static str,
}

/// The saved language or, until one is picked, the closest to the OS's.
pub fn stored_lang(repo: &TaskRepo) -> Lang {
    repo.setting(KEY_LANGUAGE)
        .ok()
        .flatten()
        .and_then(|code| Lang::from_code(&code))
        .unwrap_or_else(|| {
            sys_locale::get_locale()
                .map(|locale| Lang::from_locale(&locale))
                .unwrap_or_default()
        })
}

/// The saved view, or the default when none (or an unknown one) is saved.
fn task_view(saved: Option<&str>) -> &'static str {
    saved
        .and_then(|code| TASK_VIEWS.iter().find(|view| **view == code))
        .copied()
        .unwrap_or(TASK_VIEWS[0])
}

pub fn get(app: &AppHandle) -> Settings {
    let state = app.state::<AppState>();
    let saved = state.repo.lock().unwrap().setting(KEY_TASK_VIEW).ok().flatten();
    Settings {
        language: state.lang().code(),
        task_view: task_view(saved.as_deref()),
        autostart: app.autolaunch().is_enabled().unwrap_or_else(|e| {
            eprintln!("can't read the autostart setting: {e}");
            false
        }),
    }
}

fn emit(app: &AppHandle) -> Settings {
    let settings = get(app);
    let _ = app.emit(SETTINGS_CHANGED, settings.clone());
    settings
}

/// Saves the language and re-words the duck and the tray menu at once.
pub fn set_language(app: &AppHandle, code: &str) -> Result<Settings, String> {
    let lang = Lang::from_code(code).ok_or_else(|| format!("unknown language: {code}"))?;
    let state = app.state::<AppState>();
    state
        .repo
        .lock()
        .unwrap()
        .set_setting(KEY_LANGUAGE, lang.code())
        .map_err(|e| e.to_string())?;
    state.set_lang(lang);
    if let Err(e) = tray::set_language(app, lang) {
        eprintln!("failed to update the tray menu: {e}");
    }
    // A new line in the new language, and a new tooltip.
    refresh(app);
    Ok(emit(app))
}

/// Turns opening at login on or off.
pub fn set_autostart(app: &AppHandle, enabled: bool) -> Result<Settings, String> {
    let autolaunch = app.autolaunch();
    let result = if enabled {
        autolaunch.enable()
    } else {
        autolaunch.disable()
    };
    result.map_err(|e| e.to_string())?;
    Ok(emit(app))
}

/// Saves how the task panel lays out the list.
pub fn set_task_view(app: &AppHandle, view: &str) -> Result<Settings, String> {
    if !TASK_VIEWS.contains(&view) {
        return Err(format!("unknown task view: {view}"));
    }
    app.state::<AppState>()
        .repo
        .lock()
        .unwrap()
        .set_setting(KEY_TASK_VIEW, view)
        .map_err(|e| e.to_string())?;
    Ok(emit(app))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_view_falls_back_to_grouped() {
        assert_eq!(task_view(None), "grouped");
        assert_eq!(task_view(Some("agenda")), "agenda");
        // "list" was the plain list, since removed.
        assert_eq!(task_view(Some("list")), "grouped");
    }
}
