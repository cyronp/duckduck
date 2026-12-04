//! App settings shown on the panel's settings page: the language, the task
//! list's view, when the duck naps and when reminders go off (kept in the
//! settings table) and opening at login (kept by the OS, through the autostart
//! plugin). Notion has its own module.

use chrono::Duration;
use mascot_core::{Lang, TaskRepo, DEFAULT_REMINDERS};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;

use crate::state::{refresh, AppState};
use crate::tray;

const KEY_LANGUAGE: &str = "app.language";
const KEY_TASK_VIEW: &str = "panel.task_view";
const KEY_IDLE_MINUTES: &str = "duck.idle_minutes";
const KEY_NAP_EXPLAINED: &str = "duck.nap_explained";
const KEY_REMINDERS: &str = "reminders.minutes";

/// After how many minutes without interaction the duck naps; 0 never.
pub const IDLE_CHOICES: [u32; 5] = [0, 5, 10, 15, 30];
const DEFAULT_IDLE_MINUTES: u32 = 5;
/// How long before a due date a reminder can go off, in minutes.
pub const REMINDER_CHOICES: [u32; 5] = [24 * 60, 120, 60, 30, 15];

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
    /// One of [`IDLE_CHOICES`]: after how many minutes without interaction the
    /// duck naps (hides until a reminder or the tray brings it back). 0: never.
    pub idle_minutes: u32,
    /// Whether the duck has already said where it goes when it naps.
    pub nap_explained: bool,
    /// Minutes before a due date to remind, from [`REMINDER_CHOICES`], largest first.
    pub reminders: Vec<u32>,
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

/// The saved nap delay, or the default.
fn idle_minutes(saved: Option<&str>) -> u32 {
    saved
        .and_then(|value| value.parse().ok())
        .filter(|minutes| IDLE_CHOICES.contains(minutes))
        .unwrap_or(DEFAULT_IDLE_MINUTES)
}

/// The saved reminder offsets in minutes, largest first, or the defaults.
/// An empty value means no reminders.
fn reminder_minutes(saved: Option<&str>) -> Vec<u32> {
    let Some(saved) = saved else {
        return DEFAULT_REMINDERS
            .iter()
            .map(|d| d.num_minutes() as u32)
            .collect();
    };
    let mut minutes: Vec<u32> = saved
        .split(',')
        .filter_map(|m| m.trim().parse().ok())
        .filter(|m| REMINDER_CHOICES.contains(m))
        .collect();
    minutes.sort_unstable_by(|a, b| b.cmp(a));
    minutes.dedup();
    minutes
}

/// How long before a due date to remind.
pub fn reminder_offsets(repo: &TaskRepo) -> Vec<Duration> {
    let saved = repo.setting(KEY_REMINDERS).ok().flatten();
    reminder_minutes(saved.as_deref())
        .into_iter()
        .map(|m| Duration::minutes(m.into()))
        .collect()
}

pub fn get(app: &AppHandle) -> Settings {
    let state = app.state::<AppState>();
    let (view, idle, explained, reminders) = {
        let repo = state.repo.lock().unwrap();
        let read = |key| repo.setting(key).ok().flatten();
        (
            read(KEY_TASK_VIEW),
            read(KEY_IDLE_MINUTES),
            read(KEY_NAP_EXPLAINED),
            read(KEY_REMINDERS),
        )
    };
    Settings {
        language: state.lang().code(),
        task_view: task_view(view.as_deref()),
        idle_minutes: idle_minutes(idle.as_deref()),
        nap_explained: explained.is_some(),
        reminders: reminder_minutes(reminders.as_deref()),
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
    save(app, KEY_TASK_VIEW, view)
}

/// Sets after how many minutes without interaction the duck naps (0: never).
pub fn set_idle_minutes(app: &AppHandle, minutes: u32) -> Result<Settings, String> {
    if !IDLE_CHOICES.contains(&minutes) {
        return Err(format!("unsupported nap delay: {minutes} min"));
    }
    save(app, KEY_IDLE_MINUTES, &minutes.to_string())
}

/// Sets how long before a due date reminders go off, in minutes. Empty turns
/// them off.
pub fn set_reminders(app: &AppHandle, minutes: &[u32]) -> Result<Settings, String> {
    if let Some(m) = minutes.iter().find(|m| !REMINDER_CHOICES.contains(m)) {
        return Err(format!("unsupported reminder: {m} min before"));
    }
    let value = minutes
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    save(app, KEY_REMINDERS, &value)
}

/// Remembers that the duck said where it goes when it naps, so it only
/// explains it once.
pub fn set_nap_explained(app: &AppHandle) {
    if let Err(e) = save(app, KEY_NAP_EXPLAINED, "1") {
        eprintln!("can't save that the nap was explained: {e}");
    }
}

fn save(app: &AppHandle, key: &str, value: &str) -> Result<Settings, String> {
    app.state::<AppState>()
        .repo
        .lock()
        .unwrap()
        .set_setting(key, value)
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

    #[test]
    fn idle_minutes_falls_back_to_five() {
        assert_eq!(idle_minutes(None), 5);
        assert_eq!(idle_minutes(Some("0")), 0);
        assert_eq!(idle_minutes(Some("15")), 15);
        assert_eq!(idle_minutes(Some("7")), 5);
        assert_eq!(idle_minutes(Some("soon")), 5);
    }

    #[test]
    fn reminders_default_sort_and_skip_unknown_values() {
        assert_eq!(reminder_minutes(None), [120, 15]);
        assert_eq!(reminder_minutes(Some("")), Vec::<u32>::new());
        assert_eq!(reminder_minutes(Some("15,1440,15,7,x,60")), [1440, 60, 15]);
    }
}
