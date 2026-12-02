//! App settings shown on the panel's settings page: the language (kept in the
//! settings table) and opening at login (kept by the OS, through the
//! autostart plugin). Notion has its own module.

use mascot_core::{Lang, TaskRepo};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;

use crate::state::{refresh, AppState};
use crate::tray;

const KEY_LANGUAGE: &str = "app.language";

/// Emitted with the [`Settings`] whenever one changes, so both windows follow.
pub const SETTINGS_CHANGED: &str = "settings-changed";

#[derive(Debug, Clone, Serialize)]
pub struct Settings {
    /// A [`Lang`] code: `en` or `pt-BR`.
    pub language: &'static str,
    /// Whether the app opens when you sign in.
    pub autostart: bool,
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

pub fn get(app: &AppHandle) -> Settings {
    Settings {
        language: app.state::<AppState>().lang().code(),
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
