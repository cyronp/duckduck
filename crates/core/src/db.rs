//! SQLite storage for tasks.

use std::path::Path;

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{params, types::Type, Connection, OptionalExtension, Row};
use uuid::Uuid;

use crate::model::{NewTask, Task};

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error("task not found: {0}")]
    NotFound(String),
    #[error("task title must not be empty")]
    EmptyTitle,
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
];

const COLUMNS: &str =
    "id, title, notes, due_at, completed_at, created_at, notified_at, source, external_id";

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
            notes: new.notes.filter(|n| !n.trim().is_empty()),
            due_at: new.due_at,
            completed_at: None,
            created_at: now,
            notified_at: None,
            source: "local".into(),
            external_id: None,
        };
        self.conn.execute(
            &format!("INSERT INTO tasks ({COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)"),
            params![
                task.id,
                task.title,
                task.notes,
                task.due_at.map(fmt),
                task.completed_at.map(fmt),
                fmt(task.created_at),
                task.notified_at.map(fmt),
                task.source,
                task.external_id,
            ],
        )?;
        Ok(task)
    }

    /// Marks a pending task as done at `now`, or a done task as pending again.
    pub fn toggle(&self, id: &str, now: DateTime<Utc>) -> Result<Task> {
        let task = self.get(id)?;
        let completed_at = if task.is_done() { None } else { Some(fmt(now)) };
        self.conn.execute(
            "UPDATE tasks SET completed_at = ?1 WHERE id = ?2",
            params![completed_at, id],
        )?;
        self.get(id)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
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
