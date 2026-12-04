//! Task Mascot domain logic. Deliberately free of any Tauri dependency so it can
//! be reused by another shell (e.g. a GPUI front end) later.

pub mod db;
pub mod lang;
pub mod model;
pub mod mood;
pub mod speech;
pub mod stats;

pub use db::{DbError, TaskRepo};
pub use lang::Lang;
pub use model::{NewTask, RemoteTask, Stats, SyncSummary, Task};
pub use mood::{compute_mood, Mood, MoodTracker};
pub use speech::{SpeechGenerator, TemplateSpeech};
pub use stats::{
    compute_stats, display_order, is_night_hour, next_task, reminders_due, Reminder,
    DEFAULT_REMINDERS,
};
