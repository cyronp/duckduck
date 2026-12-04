//! The 60 s loop: reminders before due dates, tray tooltip, a `tasks-changed`
//! tick so the mood follows the clock, and re-anchoring the widget.

use std::time::Duration;

use chrono::{Local, Timelike, Utc};
use mascot_core::{
    is_night_hour, reminders_due, speech::format_duration, stats::DUE_SOON_WINDOW, Lang, Task,
};
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::state::{refresh, AppState};
use crate::window::{self, Presence};
use crate::{busy, settings};

const TICK: Duration = Duration::from_secs(60);

pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(TICK);
        // After sleep/hibernate, run one tick instead of a burst of missed ones.
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            let wake = remind(&app).unwrap_or_else(|e| {
                eprintln!("reminders failed: {e:#}");
                false
            });
            refresh(&app);
            // After the refresh, so the duck comes back already saying it.
            if wake {
                window::come_back(&app);
            }
            // Follow taskbar moves and resolution changes.
            window::reanchor(&app);
        }
    });
}

/// Sends the reminders that are due, each once. The duck says the nearest one
/// (coming back from a nap for it); the rest, and any while the duck is closed
/// or you're in a fullscreen app, become Windows notifications. At night only
/// the reminders of the next 2 hours go off; earlier ones wait for the morning.
///
/// Returns whether the duck should come back from a nap.
fn remind(app: &AppHandle) -> anyhow::Result<bool> {
    let state = app.state::<AppState>();
    let now = Utc::now();
    let due: Vec<Task> = {
        let repo = state.repo.lock().unwrap();
        let tasks = repo.list()?;
        let mut offsets = settings::reminder_offsets(&repo);
        if is_night_hour(Local::now().hour()) {
            offsets.retain(|o| *o <= DUE_SOON_WINDOW);
        }
        let due: Vec<Task> = reminders_due(&tasks, now, &offsets)
            .into_iter()
            .map(|r| r.task.clone())
            .collect();
        for task in &due {
            repo.mark_notified(&task.id, now)?;
        }
        due
    };
    let Some((nearest, rest)) = due.split_first() else {
        return Ok(false);
    };

    let presence = window::presence(app);
    let busy = busy::user_busy();
    let duck_says = match presence {
        Presence::Visible => true,
        Presence::Away => !busy,
        Presence::Closed => false,
    };
    if duck_says {
        state.announce(nearest);
    }
    // Over a fullscreen app the visible duck may be covered: notify as well.
    let toast_nearest = !duck_says || busy;
    let toasts = toast_nearest.then_some(nearest).into_iter().chain(rest);
    for task in toasts {
        if let Err(e) = toast(app, task, state.lang()) {
            eprintln!("failed to show a reminder: {e}");
        }
    }
    Ok(duck_says && presence == Presence::Away)
}

fn toast(app: &AppHandle, task: &Task, lang: Lang) -> tauri_plugin_notification::Result<()> {
    let Some(due) = task.due_at else {
        return Ok(());
    };
    let at = due.with_timezone(&Local).format("%H:%M");
    let left = format_duration(due - Utc::now());
    let body = match lang {
        Lang::En => format!("Due at {at} (in {left})"),
        Lang::PtBr => format!("Vence às {at} (em {left})"),
    };
    app.notification()
        .builder()
        .title(&task.title)
        .body(body)
        .show()
}
