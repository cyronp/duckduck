//! SQLite storage for tasks.

use std::collections::HashSet;
use std::path::Path;

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{params, types::Type, Connection, OptionalExtension, Row};
use uuid::Uuid;

use crate::model::{NewTask, RemoteTask, SyncSummary, Task};

/// `source` of tasks created in the app. Tasks from any other source change
/// only through [`TaskRepo::sync_source`] and [`TaskRepo::upsert_synced`]:
/// edits go to the provider first, and come back from it.
pub const LOCAL_SOURCE: &str = "local";

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error("task not found: {0}")]
    NotFound(String),
    #[error("task title must not be empty")]
    EmptyTitle,
    #[error("this task comes from {0}; change it there")]
    ReadOnly(String),
}

pub type Result<T> = std::result::Result<T, DbError>;

/// Ordered list of migrations. `PRAGMA user_version` stores how many have run,
/// so a new migration is appended here and never edited once released.
const MIGRATIONS: &[&str] = &[
    // 1: initial schema
    "CREATE TABLE IF NOT EXISTS tasks (
        id            TEXT PRIMARY KEY,
        title         TEXT NOT NULL,
        notes         TEXT,
        due_at        TEXT,
        completed_at  TEXT,
        created_at    TEXT NOT NULL,
        notified_at   TEXT,
        source        TEXT NOT NULL DEFAULT 'local',
        external_id   TEXT
    );
    CREATE INDEX IF NOT EXISTS idx_tasks_due ON tasks(due_at);",
    // 2: synced tasks are matched by (source, external_id); app settings
    "CREATE UNIQUE INDEX IF NOT EXISTS idx_tasks_external
        ON tasks(source, external_id) WHERE external_id IS NOT NULL;
    CREATE TABLE IF NOT EXISTS settings (
        key   TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );",
    // 3: start dates, and a synced task's provider fields (JSON)
    "ALTER TABLE tasks ADD COLUMN start_at TEXT;
    ALTER TABLE tasks ADD COLUMN properties TEXT;",
];

const COLUMNS: &str = "id, title, notes, due_at, completed_at, created_at, notified_at, source, \
                       external_id, start_at, properties";

/// Whether [`upsert`] added, changed or left a synced task.
enum Upsert {
    Added,
    Updated,
    Unchanged,
}

pub struct TaskRepo {
    conn: Connection,
}

impl TaskRepo {
    /// Opens (or creates) the database file and runs pending migrations.
    pub fn open(path: &Path) -> Result<Self> {
        Self::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        let repo = Self { conn };
        repo.migrate()?;
        Ok(repo)
    }

    fn migrate(&self) -> Result<()> {
        let version: i64 = self
            .conn
            .pragma_query_value(None, "user_version", |r| r.get(0))?;
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
            let tx = self.conn.unchecked_transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", (i + 1) as i64)?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<Task>> {
        let mut stmt = self.conn.prepare(&format!("SELECT {COLUMNS} FROM tasks"))?;
        let tasks = stmt
            .query_map([], task_from_row)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(tasks)
    }

    pub fn get(&self, id: &str) -> Result<Task> {
        self.conn
            .query_row(
                &format!("SELECT {COLUMNS} FROM tasks WHERE id = ?1"),
                [id],
                task_from_row,
            )
            .optional()?
            .ok_or_else(|| DbError::NotFound(id.to_owned()))
    }

    pub fn add(&self, new: NewTask, now: DateTime<Utc>) -> Result<Task> {
        let title = new.title.trim();
        if title.is_empty() {
            return Err(DbError::EmptyTitle);
        }
        let task = Task {
            id: Uuid::new_v4().to_string(),
            title: title.to_owned(),
            notes: clean_notes(new.notes),
            start_at: new.start_at,
            due_at: new.due_at,
            completed_at: None,
            created_at: now,
            notified_at: None,
            source: LOCAL_SOURCE.into(),
            external_id: None,
            properties: None,
        };
        self.conn.execute(
            &format!(
                "INSERT INTO tasks ({COLUMNS})
                 VALUES (?1, ?2, ?3, ?4, NULL, ?5, NULL, ?6, NULL, ?7, NULL)"
            ),
            params![
                task.id,
                task.title,
                task.notes,
                task.due_at.map(fmt),
                fmt(task.created_at),
                task.source,
                task.start_at.map(fmt),
            ],
        )?;
        Ok(task)
    }

    /// Replaces a local task's title, description and dates. A new due date
    /// clears `notified_at`, so the new deadline notifies.
    pub fn update(&self, id: &str, edit: NewTask) -> Result<Task> {
        let task = self.get(id)?;
        ensure_local(&task)?;
        let title = edit.title.trim();
        if title.is_empty() {
            return Err(DbError::EmptyTitle);
        }
        self.conn.execute(
            "UPDATE tasks SET
                title = ?1,
                notes = ?2,
                start_at = ?3,
                due_at = ?4,
                notified_at = CASE WHEN ?5 THEN NULL ELSE notified_at END
             WHERE id = ?6",
            params![
                title,
                clean_notes(edit.notes),
                edit.start_at.map(fmt),
                edit.due_at.map(fmt),
                task.due_at != edit.due_at,
                id,
            ],
        )?;
        self.get(id)
    }

    /// Marks a pending task as done at `now`, or a done task as pending again.
    pub fn toggle(&self, id: &str, now: DateTime<Utc>) -> Result<Task> {
        let task = self.get(id)?;
        ensure_local(&task)?;
        let completed_at = if task.is_done() { None } else { Some(fmt(now)) };
        self.conn.execute(
            "UPDATE tasks SET completed_at = ?1 WHERE id = ?2",
            params![completed_at, id],
        )?;
        self.get(id)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        ensure_local(&self.get(id)?)?;
        match self.conn.execute("DELETE FROM tasks WHERE id = ?1", [id])? {
            0 => Err(DbError::NotFound(id.to_owned())),
            _ => Ok(()),
        }
    }

    pub fn mark_notified(&self, id: &str, at: DateTime<Utc>) -> Result<()> {
        self.conn.execute(
            "UPDATE tasks SET notified_at = ?1 WHERE id = ?2",
            params![fmt(at), id],
        )?;
        Ok(())
    }

    /// Makes the tasks of `source` match `remote`: adds new ones, updates the
    /// rest and removes those no longer reported. `remote` must be the
    /// provider's complete list, or tasks missing from it are deleted.
    ///
    /// A changed due date clears `notified_at`, so the new deadline notifies.
    /// A task that was already done keeps its local completion time.
    pub fn sync_source(
        &self,
        source: &str,
        remote: &[RemoteTask],
        now: DateTime<Utc>,
    ) -> Result<SyncSummary> {
        let mut summary = SyncSummary::default();
        let tx = self.conn.unchecked_transaction()?;
        {
            for task in remote {
                match upsert(&tx, source, task, now)? {
                    Upsert::Added => summary.added += 1,
                    Upsert::Updated => summary.updated += 1,
                    Upsert::Unchanged => {}
                }
            }

            let keep: HashSet<&str> = remote.iter().map(|t| t.external_id.as_str()).collect();
            let mut all = tx.prepare("SELECT id, external_id FROM tasks WHERE source = ?1")?;
            let stale: Vec<String> = all
                .query_map([source], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?
                .into_iter()
                .filter(|(_, ext)| !ext.as_deref().is_some_and(|e| keep.contains(e)))
                .map(|(id, _)| id)
                .collect();
            for id in stale {
                tx.execute("DELETE FROM tasks WHERE id = ?1", [id])?;
                summary.removed += 1;
            }
        }
        tx.commit()?;
        Ok(summary)
    }

    /// Adds or updates one synced task, as its provider reported it after a
    /// change made from the app. Other tasks of `source` are left alone.
    pub fn upsert_synced(
        &self,
        source: &str,
        remote: &RemoteTask,
        now: DateTime<Utc>,
    ) -> Result<Task> {
        upsert(&self.conn, source, remote, now)?;
        Ok(self.conn.query_row(
            &format!("SELECT {COLUMNS} FROM tasks WHERE source = ?1 AND external_id = ?2"),
            params![source, remote.external_id],
            task_from_row,
        )?)
    }

    /// Moves every task of `from` to `to`, e.g. when a provider's sources get
    /// more specific. Returns how many moved.
    pub fn rename_source(&self, from: &str, to: &str) -> Result<usize> {
        Ok(self
            .conn
            .execute("UPDATE tasks SET source = ?2 WHERE source = ?1", [from, to])?)
    }

    /// Deletes every task of `source`, e.g. when its provider is disconnected.
    pub fn delete_source(&self, source: &str) -> Result<usize> {
        Ok(self
            .conn
            .execute("DELETE FROM tasks WHERE source = ?1", [source])?)
    }

    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| {
                r.get(0)
            })
            .optional()?)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn delete_setting(&self, key: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM settings WHERE key = ?1", [key])?;
        Ok(())
    }
}

/// Adds a synced task, or updates it when anything changed. A changed due
/// date clears `notified_at`; a task that was already done keeps its local
/// completion time.
fn upsert(conn: &Connection, source: &str, task: &RemoteTask, now: DateTime<Utc>) -> Result<Upsert> {
    let existing = conn
        .prepare_cached(
            "SELECT id, due_at, completed_at FROM tasks WHERE source = ?1 AND external_id = ?2",
        )?
        .query_row(params![source, task.external_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                date_col(row, 1)?,
                date_col(row, 2)?,
            ))
        })
        .optional()?;
    let title = match task.title.trim() {
        "" => "Untitled",
        t => t,
    };
    let notes = clean_notes(task.notes.clone());
    let properties = task.properties.as_ref().map(|p| p.to_string());
    match existing {
        None => {
            conn.execute(
                &format!(
                    "INSERT INTO tasks ({COLUMNS})
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL, ?7, ?8, ?9, ?10)"
                ),
                params![
                    Uuid::new_v4().to_string(),
                    title,
                    notes,
                    task.due_at.map(fmt),
                    task.completed_at.map(fmt),
                    fmt(now),
                    source,
                    task.external_id,
                    task.start_at.map(fmt),
                    properties,
                ],
            )?;
            Ok(Upsert::Added)
        }
        Some((id, due_at, completed_at)) => {
            let completed_at = task.completed_at.map(|c| completed_at.unwrap_or(c));
            let changed = conn.execute(
                "UPDATE tasks SET
                    title = ?1,
                    notes = ?2,
                    start_at = ?3,
                    due_at = ?4,
                    completed_at = ?5,
                    properties = ?6,
                    notified_at = CASE WHEN ?7 THEN NULL ELSE notified_at END
                 WHERE id = ?8
                   AND (title IS NOT ?1 OR notes IS NOT ?2 OR start_at IS NOT ?3
                        OR due_at IS NOT ?4 OR completed_at IS NOT ?5 OR properties IS NOT ?6)",
                params![
                    title,
                    notes,
                    task.start_at.map(fmt),
                    task.due_at.map(fmt),
                    completed_at.map(fmt),
                    properties,
                    due_at != task.due_at,
                    id,
                ],
            )?;
            Ok(if changed > 0 {
                Upsert::Updated
            } else {
                Upsert::Unchanged
            })
        }
    }
}

/// A description with only whitespace is no description.
fn clean_notes(notes: Option<String>) -> Option<String> {
    notes.filter(|n| !n.trim().is_empty())
}

fn ensure_local(task: &Task) -> Result<()> {
    if task.source == LOCAL_SOURCE {
        Ok(())
    } else {
        Err(DbError::ReadOnly(provider_name(&task.source)))
    }
}

/// "notion" or "notion:<database id>" -> "Notion", for messages.
fn provider_name(source: &str) -> String {
    let provider = source.split(':').next().unwrap_or(source);
    let mut chars = provider.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// RFC 3339 in UTC with a `Z` suffix, so stored dates also sort as text.
fn fmt(dt: DateTime<Utc>) -> String {
    dt.to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn date_col(row: &Row, idx: usize) -> rusqlite::Result<Option<DateTime<Utc>>> {
    let Some(text) = row.get::<_, Option<String>>(idx)? else {
        return Ok(None);
    };
    DateTime::parse_from_rfc3339(&text)
        .map(|dt| Some(dt.with_timezone(&Utc)))
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(idx, Type::Text, Box::new(e)))
}

fn task_from_row(row: &Row) -> rusqlite::Result<Task> {
    Ok(Task {
        id: row.get(0)?,
        title: row.get(1)?,
        notes: row.get(2)?,
        due_at: date_col(row, 3)?,
        completed_at: date_col(row, 4)?,
        created_at: date_col(row, 5)?.ok_or(rusqlite::Error::InvalidColumnType(
            5,
            "created_at".into(),
            Type::Null,
        ))?,
        notified_at: date_col(row, 6)?,
        source: row.get(7)?,
        external_id: row.get(8)?,
        start_at: date_col(row, 9)?,
        properties: row
            .get::<_, Option<String>>(10)?
            .map(|text| serde_json::from_str(&text))
            .transpose()
            .map_err(|e| rusqlite::Error::FromSqlConversionFailure(10, Type::Text, Box::new(e)))?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 3, 10, 15, 0, 0).unwrap()
    }

    fn new_task(title: &str) -> NewTask {
        NewTask {
            title: title.into(),
            ..NewTask::default()
        }
    }

    #[test]
    fn add_and_list_round_trip() {
        let repo = TaskRepo::open_in_memory().unwrap();
        let due = now() + chrono::Duration::minutes(40);
        let added = repo
            .add(
                NewTask {
                    title: "  Q4 Report ".into(),
                    notes: None,
                    start_at: None,
                    due_at: Some(due),
                },
                now(),
            )
            .unwrap();
        assert_eq!(added.title, "Q4 Report");
        assert_eq!(added.source, "local");
        assert_eq!(repo.list().unwrap(), vec![added]);
    }

    #[test]
    fn rejects_empty_title() {
        let repo = TaskRepo::open_in_memory().unwrap();
        assert!(matches!(
            repo.add(new_task("   "), now()),
            Err(DbError::EmptyTitle)
        ));
    }

    #[test]
    fn toggle_sets_and_clears_completed_at() {
        let repo = TaskRepo::open_in_memory().unwrap();
        let t = repo.add(new_task("a"), now()).unwrap();
        assert_eq!(repo.toggle(&t.id, now()).unwrap().completed_at, Some(now()));
        assert_eq!(repo.toggle(&t.id, now()).unwrap().completed_at, None);
    }

    #[test]
    fn delete_and_not_found() {
        let repo = TaskRepo::open_in_memory().unwrap();
        let t = repo.add(new_task("a"), now()).unwrap();
        repo.delete(&t.id).unwrap();
        assert!(repo.list().unwrap().is_empty());
        assert!(matches!(repo.delete(&t.id), Err(DbError::NotFound(_))));
        assert!(matches!(
            repo.toggle(&t.id, now()),
            Err(DbError::NotFound(_))
        ));
    }

    #[test]
    fn mark_notified_persists() {
        let repo = TaskRepo::open_in_memory().unwrap();
        let t = repo.add(new_task("a"), now()).unwrap();
        repo.mark_notified(&t.id, now()).unwrap();
        assert_eq!(repo.get(&t.id).unwrap().notified_at, Some(now()));
    }

    fn remote(id: &str, title: &str) -> RemoteTask {
        RemoteTask {
            external_id: id.into(),
            title: title.into(),
            notes: None,
            start_at: None,
            due_at: None,
            completed_at: None,
            properties: None,
        }
    }

    fn by_external(repo: &TaskRepo, id: &str) -> Task {
        repo.list()
            .unwrap()
            .into_iter()
            .find(|t| t.external_id.as_deref() == Some(id))
            .unwrap()
    }

    #[test]
    fn sync_adds_updates_and_removes() {
        let repo = TaskRepo::open_in_memory().unwrap();
        let local = repo.add(new_task("local"), now()).unwrap();

        let s = repo
            .sync_source("notion", &[remote("a", "A"), remote("b", "B")], now())
            .unwrap();
        assert_eq!((s.added, s.updated, s.removed), (2, 0, 0));
        assert_eq!(by_external(&repo, "a").source, "notion");

        // Unchanged tasks don't count as updated; "b" is gone remotely.
        let s = repo
            .sync_source("notion", &[remote("a", "A"), remote("c", "C")], now())
            .unwrap();
        assert_eq!((s.added, s.updated, s.removed), (1, 0, 1));

        let s = repo
            .sync_source("notion", &[remote("a", "A renamed")], now())
            .unwrap();
        assert_eq!((s.added, s.updated, s.removed), (0, 1, 1));
        assert_eq!(by_external(&repo, "a").title, "A renamed");

        // Local tasks are never touched by a sync.
        repo.sync_source("notion", &[], now()).unwrap();
        assert_eq!(repo.list().unwrap(), vec![local]);
    }

    #[test]
    fn sync_keeps_notified_at_unless_due_changes() {
        let repo = TaskRepo::open_in_memory().unwrap();
        let due = now() + chrono::Duration::minutes(10);
        let mut task = RemoteTask {
            due_at: Some(due),
            ..remote("a", "A")
        };
        repo.sync_source("notion", &[task.clone()], now()).unwrap();
        let id = by_external(&repo, "a").id;
        repo.mark_notified(&id, now()).unwrap();

        repo.sync_source("notion", &[task.clone()], now()).unwrap();
        assert_eq!(repo.get(&id).unwrap().notified_at, Some(now()));

        task.due_at = Some(due + chrono::Duration::hours(1));
        repo.sync_source("notion", &[task], now()).unwrap();
        assert_eq!(repo.get(&id).unwrap().notified_at, None);
    }

    #[test]
    fn sync_keeps_first_completion_time() {
        let repo = TaskRepo::open_in_memory().unwrap();
        let later = now() + chrono::Duration::hours(3);
        let done = |at| RemoteTask {
            completed_at: Some(at),
            ..remote("a", "A")
        };
        repo.sync_source("notion", &[done(now())], now()).unwrap();
        repo.sync_source("notion", &[done(later)], later).unwrap();
        assert_eq!(by_external(&repo, "a").completed_at, Some(now()));

        repo.sync_source("notion", &[remote("a", "A")], later)
            .unwrap();
        assert_eq!(by_external(&repo, "a").completed_at, None);
    }

    #[test]
    fn synced_tasks_are_read_only() {
        let repo = TaskRepo::open_in_memory().unwrap();
        repo.sync_source("notion", &[remote("a", "A")], now())
            .unwrap();
        let id = by_external(&repo, "a").id;
        assert!(matches!(repo.toggle(&id, now()), Err(DbError::ReadOnly(p)) if p == "Notion"));
        assert!(matches!(repo.delete(&id), Err(DbError::ReadOnly(_))));
        assert_eq!(repo.delete_source("notion").unwrap(), 1);
        assert!(repo.list().unwrap().is_empty());
    }

    #[test]
    fn renamed_sources_keep_their_tasks() {
        let repo = TaskRepo::open_in_memory().unwrap();
        repo.sync_source("notion", &[remote("a", "A"), remote("b", "B")], now())
            .unwrap();
        assert_eq!(repo.rename_source("notion", "notion:db1").unwrap(), 2);
        let task = by_external(&repo, "a");
        assert_eq!(task.source, "notion:db1");
        // Still read-only, and still named after the provider.
        assert!(matches!(repo.toggle(&task.id, now()), Err(DbError::ReadOnly(p)) if p == "Notion"));
        // Syncing the new source matches the moved tasks instead of adding them again.
        repo.sync_source("notion:db1", &[remote("a", "A")], now())
            .unwrap();
        assert_eq!(repo.list().unwrap().len(), 1);
    }

    #[test]
    fn upsert_synced_changes_one_task() {
        let repo = TaskRepo::open_in_memory().unwrap();
        repo.sync_source("notion", &[remote("a", "A"), remote("b", "B")], now())
            .unwrap();
        let edited = RemoteTask {
            notes: Some("details".into()),
            start_at: Some(now()),
            completed_at: Some(now()),
            properties: Some(serde_json::json!([{ "name": "Tags" }])),
            ..remote("a", "A2")
        };
        let task = repo.upsert_synced("notion", &edited, now()).unwrap();
        assert_eq!(task.title, "A2");
        assert_eq!(task.notes.as_deref(), Some("details"));
        assert_eq!((task.start_at, task.completed_at), (Some(now()), Some(now())));
        assert_eq!(task.properties, edited.properties);
        // "b" isn't in the upsert, and stays.
        assert_eq!(by_external(&repo, "b").title, "B");

        let added = repo.upsert_synced("notion", &remote("c", "C"), now()).unwrap();
        assert_eq!((added.source.as_str(), added.title.as_str()), ("notion", "C"));
    }

    #[test]
    fn update_edits_local_tasks_only() {
        let repo = TaskRepo::open_in_memory().unwrap();
        let due = now() + chrono::Duration::hours(1);
        let t = repo
            .add(NewTask { due_at: Some(due), ..new_task("a") }, now())
            .unwrap();
        repo.mark_notified(&t.id, now()).unwrap();

        let edit = |title: &str, due_at| NewTask {
            title: title.into(),
            notes: Some("  ".into()),
            start_at: Some(now()),
            due_at,
        };
        // Same due date: still notified. Blank notes are dropped.
        let same = repo.update(&t.id, edit(" b ", Some(due))).unwrap();
        assert_eq!((same.title.as_str(), same.notes, same.start_at), ("b", None, Some(now())));
        assert_eq!(same.notified_at, Some(now()));
        let moved = repo.update(&t.id, edit("b", Some(due + chrono::Duration::hours(1)))).unwrap();
        assert_eq!(moved.notified_at, None);
        assert!(matches!(repo.update(&t.id, edit(" ", None)), Err(DbError::EmptyTitle)));

        repo.sync_source("notion", &[remote("x", "X")], now()).unwrap();
        let synced = by_external(&repo, "x").id;
        assert!(matches!(repo.update(&synced, edit("Y", None)), Err(DbError::ReadOnly(_))));
    }

    #[test]
    fn settings_round_trip() {
        let repo = TaskRepo::open_in_memory().unwrap();
        assert_eq!(repo.setting("k").unwrap(), None);
        repo.set_setting("k", "1").unwrap();
        repo.set_setting("k", "2").unwrap();
        assert_eq!(repo.setting("k").unwrap().as_deref(), Some("2"));
        repo.delete_setting("k").unwrap();
        assert_eq!(repo.setting("k").unwrap(), None);
    }

    #[test]
    fn data_survives_reopen_and_migrations_are_idempotent() {
        let path = std::env::temp_dir().join(format!("task-mascot-test-{}.db", Uuid::new_v4()));
        let id = {
            let repo = TaskRepo::open(&path).unwrap();
            repo.add(new_task("persisted"), now()).unwrap().id
        };
        let repo = TaskRepo::open(&path).unwrap();
        assert_eq!(repo.get(&id).unwrap().title, "persisted");
        let version: i64 = repo
            .conn
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
        assert_eq!(version as usize, MIGRATIONS.len());
        drop(repo);
        let _ = std::fs::remove_file(path);
    }
}
