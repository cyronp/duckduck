//! Shared app state and the "something changed" refresh path.

use std::path::Path;
use std::sync::Mutex;

use anyhow::Context;
use chrono::{Local, Utc};
use mascot_core::{
    compute_mood, compute_stats, next_task, DbError, Mood, MoodTracker, SpeechGenerator, Stats,
    TaskRepo, TemplateSpeech,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::tray;

/// Emitted after any change (mutations, background ticks) so the UI re-fetches.
pub const TASKS_CHANGED: &str = "tasks-changed";

pub struct AppState {
    pub repo: Mutex<TaskRepo>,
    mood: Mutex<MoodTracker>,
    speech: Box<dyn SpeechGenerator>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MascotState {
    pub mood: Mood,
    pub speech: String,
    pub stats: Stats,
}

impl AppState {
    pub fn open(db_path: &Path) -> anyhow::Result<Self> {
        let repo = TaskRepo::open(db_path)
            .with_context(|| format!("opening database at {}", db_path.display()))?;
        Ok(Self {
            repo: Mutex::new(repo),
            mood: Mutex::new(MoodTracker::new()),
            speech: Box::new(TemplateSpeech),
        })
    }

    /// Computes stats and the displayed mood (through the hysteresis tracker)
    /// and asks the speech generator for a line.
    pub fn mascot_state(&self) -> Result<MascotState, DbError> {
        let tasks = self.repo.lock().unwrap().list()?;
        let now = Local::now();
        let now_utc = now.with_timezone(&Utc);
        let stats = compute_stats(&tasks, now);
        let mood = self
            .mood
            .lock()
            .unwrap()
            .update(compute_mood(&stats), now_utc);
        let speech = self.speech.speak(mood, &stats, next_task(&tasks), now_utc);
        Ok(MascotState {
            mood,
            speech,
            stats,
        })
    }
}

/// Re-evaluates the mood, updates the tray tooltip and tells the UI to re-fetch.
pub fn refresh(app: &AppHandle) {
    let state = app.state::<AppState>();
    match state.mascot_state() {
        Ok(s) => tray::set_tooltip(app, &tooltip(&s)),
        Err(e) => eprintln!("refresh failed: {e}"),
    }

    // A calmer mood is waiting out its hold time: refresh again once it may
    // show, instead of leaving it to the next 60 s tick.
    let settles_at = state.mood.lock().unwrap().settles_at();
    if let Some(at) = settles_at {
        let wait = (at - Utc::now()).to_std().unwrap_or_default();
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(wait + std::time::Duration::from_millis(250)).await;
            refresh(&app);
        });
    }

    let _ = app.emit(TASKS_CHANGED, ());
}

fn tooltip(s: &MascotState) -> String {
    format!(
        "{} {} overdue · {} pending",
        s.mood.emoji(),
        s.stats.overdue,
        s.stats.pending
    )
}
