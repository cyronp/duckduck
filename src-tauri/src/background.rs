//! The 60 s loop: "due soon" notifications, tray tooltip, a `tasks-changed`
//! tick so the mood follows the clock, and re-anchoring the widget.

use std::time::Duration;

use chrono::{Local, Utc};
use mascot_core::{speech::format_duration, tasks_to_notify, Lang};
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::state::{refresh, AppState};
use crate::window;

const TICK: Duration = Duration::from_secs(60);

pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(TICK);
        // After sleep/hibernate, run one tick instead of a burst of missed ones.
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            if let Err(e) = notify_due_soon(&app) {
                eprintln!("background tick failed: {e:#}");
            }
            refresh(&app);
            // Follow taskbar moves and resolution changes.
            window::reanchor(&app);
        }
    });
}

/// Sends one toast per task due within 15 minutes, then records `notified_at`
/// so it never fires twice.
fn notify_due_soon(app: &AppHandle) -> anyhow::Result<()> {
    let state = app.state::<AppState>();
    let repo = state.repo.lock().unwrap();
    let tasks = repo.list()?;
    let now = Utc::now();
    let lang = state.lang();

    for task in tasks_to_notify(&tasks, now) {
        let Some(due) = task.due_at else { continue };
        let at = due.with_timezone(&Local).format("%H:%M");
        let left = format_duration(due - now);
        let body = match lang {
            Lang::En => format!("Due at {at} (in {left})"),
            Lang::PtBr => format!("Vence às {at} (em {left})"),
        };
        app.notification()
            .builder()
            .title(&task.title)
            .body(body)
            .show()?;
        repo.mark_notified(&task.id, now)?;
    }
    Ok(())
}
