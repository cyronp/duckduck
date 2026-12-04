//! Shared app state and the "something changed" refresh path.

use std::path::Path;
use std::sync::Mutex;

use anyhow::Context;
use chrono::{DateTime, Duration, Local, Utc};
use mascot_core::{
    compute_mood, compute_stats, next_task,
    speech::{plural, reminder_line},
    DbError, Lang, Mood, MoodTracker, SpeechGenerator, Stats, Task, TaskRepo, TemplateSpeech,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::{settings, tray};

/// Emitted after any change (mutations, background ticks) so the UI re-fetches.
pub const TASKS_CHANGED: &str = "tasks-changed";

pub struct AppState {
    pub repo: Mutex<TaskRepo>,
    mood: Mutex<MoodTracker>,
    /// What the duck, the tray and notifications speak.
    lang: Mutex<Lang>,
    speech: Box<dyn SpeechGenerator>,
    /// The reminder the duck is announcing, in place of its usual lines.
    announcement: Mutex<Option<Announcement>>,
}

/// A reminder the duck speaks until it's seen, and for [`ANNOUNCE_LINGER`] after.
#[derive(Debug, Clone)]
struct Announcement {
    task_id: String,
    /// The due date it reminds of. A new one ends the announcement.
    due_at: DateTime<Utc>,
    /// When the duck was pointed at or clicked while saying it.
    seen_at: Option<DateTime<Utc>>,
}

/// How long a reminder stays in the chatbox once it's been seen.
const ANNOUNCE_LINGER: Duration = Duration::seconds(60);

#[derive(Debug, Clone, Serialize)]
pub struct MascotState {
    pub mood: Mood,
    pub speech: String,
    pub stats: Stats,
    /// The duck is announcing a reminder nobody has seen yet: it doesn't nap
    /// until it's pointed at or clicked.
    pub pinned: bool,
}

impl AppState {
    pub fn open(db_path: &Path) -> anyhow::Result<Self> {
        let repo = TaskRepo::open(db_path)
            .with_context(|| format!("opening database at {}", db_path.display()))?;
        let lang = settings::stored_lang(&repo);
        Ok(Self {
            repo: Mutex::new(repo),
            mood: Mutex::new(MoodTracker::new()),
            lang: Mutex::new(lang),
            speech: Box::new(TemplateSpeech),
            announcement: Mutex::new(None),
        })
    }

    /// Makes the duck say `task`'s reminder instead of its usual lines.
    pub fn announce(&self, task: &Task) {
        let Some(due_at) = task.due_at else { return };
        *self.announcement.lock().unwrap() = Some(Announcement {
            task_id: task.id.clone(),
            due_at,
            seen_at: None,
        });
    }

    /// The reminder being announced was seen. Returns when it stops showing,
    /// or `None` if there was none to see.
    pub fn see_announcement(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let mut announcement = self.announcement.lock().unwrap();
        let a = announcement.as_mut()?;
        let seen = *a.seen_at.get_or_insert(now);
        Some(seen + ANNOUNCE_LINGER)
    }

    /// The line for the announced reminder, and whether it's still unseen.
    /// Ends the announcement once its task is done, gone or rescheduled, once
    /// it's due, and [`ANNOUNCE_LINGER`] after it was seen.
    fn announced(&self, tasks: &[Task], now: DateTime<Utc>) -> Option<(String, bool)> {
        let mut slot = self.announcement.lock().unwrap();
        let a = slot.as_ref()?;
        let over = a.seen_at.is_some_and(|seen| now - seen >= ANNOUNCE_LINGER) || a.due_at <= now;
        let task = tasks
            .iter()
            .find(|t| t.id == a.task_id && !t.is_done() && t.due_at == Some(a.due_at));
        match task {
            Some(task) if !over => Some((
                reminder_line(self.lang(), &task.title, a.due_at - now),
                a.seen_at.is_none(),
            )),
            _ => {
                *slot = None;
                None
            }
        }
    }

    pub fn lang(&self) -> Lang {
        *self.lang.lock().unwrap()
    }

    pub fn set_lang(&self, lang: Lang) {
        *self.lang.lock().unwrap() = lang;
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
        let (speech, pinned) = match self.announced(&tasks, now_utc) {
            Some(announced) => announced,
            None => (
                self.speech
                    .speak(self.lang(), mood, &stats, next_task(&tasks), now_utc),
                false,
            ),
        };
        Ok(MascotState {
            mood,
            speech,
            stats,
            pinned,
        })
    }
}

/// Re-evaluates the mood, updates the tray tooltip and tells the UI to re-fetch.
pub fn refresh(app: &AppHandle) {
    let state = app.state::<AppState>();
    match state.mascot_state() {
        Ok(s) => tray::set_tooltip(app, &tooltip(&s, state.lang())),
        Err(e) => eprintln!("refresh failed: {e}"),
    }

    // A calmer mood is waiting out its hold time: refresh again once it may
    // show, instead of leaving it to the next 60 s tick.
    let settles_at = state.mood.lock().unwrap().settles_at();
    if let Some(at) = settles_at {
        refresh_at(app, at);
    }

    let _ = app.emit(TASKS_CHANGED, ());
}

/// Refreshes once `at` has passed (plus a moment), e.g. when an announcement ends.
pub fn refresh_at(app: &AppHandle, at: DateTime<Utc>) {
    let wait = (at - Utc::now()).to_std().unwrap_or_default();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(wait + std::time::Duration::from_millis(250)).await;
        refresh(&app);
    });
}

fn tooltip(s: &MascotState, lang: Lang) -> String {
    let (overdue, pending) = (s.stats.overdue, s.stats.pending);
    let emoji = s.mood.emoji();
    match lang {
        Lang::En => format!("{emoji} {overdue} overdue · {pending} pending"),
        Lang::PtBr => format!(
            "{emoji} {} · {}",
            plural(overdue, "atrasada", "atrasadas"),
            plural(pending, "pendente", "pendentes")
        ),
    }
}
