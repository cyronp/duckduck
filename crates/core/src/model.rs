use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A task as stored in the database. Dates are UTC and serialize as RFC 3339.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub notes: Option<String>,
    pub due_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    /// When the "due soon" notification was sent, so it only fires once.
    pub notified_at: Option<DateTime<Utc>>,
    /// `"local"` for now; reserved for future providers (`"google"`, `"notion"`, ...).
    pub source: String,
    /// The task's id in the external provider. Always `None` for local tasks.
    pub external_id: Option<String>,
}

impl Task {
    pub fn is_done(&self) -> bool {
        self.completed_at.is_some()
    }
}

/// Input for creating a task.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct NewTask {
    pub title: String,
    pub notes: Option<String>,
    pub due_at: Option<DateTime<Utc>>,
}

/// Aggregate counts the mood and speech are derived from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Stats {
    /// Not completed.
    pub pending: u32,
    /// Not completed, with `due_at < now`.
    pub overdue: u32,
    /// Not completed, with `now <= due_at <= now + 2h`.
    pub due_soon: u32,
    /// Completed during the current local day.
    pub done_today: u32,
    /// Local time is between 23:00 and 07:00.
    pub is_night: bool,
}
