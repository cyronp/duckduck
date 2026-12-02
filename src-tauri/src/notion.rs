//! Notion sync (read-only): the integration token lives in the OS keychain,
//! the database ids in the settings table. Pulls every 5 minutes, on demand
//! from the panel or tray, and right after connecting.

use std::sync::Mutex;
use std::time::Duration;

use chrono::{DateTime, Utc};
use mascot_notion::{parse_database_id, Client, Error as NotionError, Fetched};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::state::{refresh, AppState};

/// `Task::source` of synced tasks.
const SOURCE: &str = "notion";
const INTERVAL: Duration = Duration::from_secs(5 * 60);

const KEYRING_SERVICE: &str = "com.taskmascot.desktop";
const KEYRING_USER: &str = "notion-token";

const KEY_DATABASE_ID: &str = "notion.database_id";
const KEY_DATA_SOURCE_ID: &str = "notion.data_source_id";
const KEY_TITLE: &str = "notion.database_title";

/// Emitted with a [`NotionStatus`] whenever it changes.
pub const NOTION_CHANGED: &str = "notion-changed";

#[derive(Default)]
pub struct NotionState {
    /// Held for a whole sync, so two never overlap.
    running: tokio::sync::Mutex<()>,
    last: Mutex<LastSync>,
}

#[derive(Default, Clone)]
struct LastSync {
    syncing: bool,
    at: Option<DateTime<Utc>>,
    error: Option<String>,
    due_property: Option<String>,
    done_property: Option<String>,
}

/// What the panel's Notion view shows.
#[derive(Debug, Clone, Serialize)]
pub struct NotionStatus {
    pub connected: bool,
    pub database_title: Option<String>,
    pub syncing: bool,
    pub last_sync: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    /// The properties tasks were read from in the last sync.
    pub due_property: Option<String>,
    pub done_property: Option<String>,
}

pub fn status(app: &AppHandle) -> NotionStatus {
    let (data_source, title) = {
        let state = app.state::<AppState>();
        let repo = state.repo.lock().unwrap();
        (
            repo.setting(KEY_DATA_SOURCE_ID).ok().flatten(),
            repo.setting(KEY_TITLE).ok().flatten(),
        )
    };
    let last = app.state::<NotionState>().last.lock().unwrap().clone();
    NotionStatus {
        connected: data_source.is_some(),
        database_title: title,
        syncing: last.syncing,
        last_sync: last.at,
        last_error: last.error,
        due_property: last.due_property,
        done_property: last.done_property,
    }
}

fn emit_status(app: &AppHandle) {
    let _ = app.emit(NOTION_CHANGED, status(app));
}

fn keyring_entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .map_err(|e| format!("can't open the system keychain: {e}"))
}

fn load_token() -> Result<String, String> {
    keyring_entry()?
        .get_password()
        .map_err(|e| format!("can't read the Notion token from the keychain: {e}"))
}

/// Checks the token and database, saves them, then runs the first sync.
pub async fn connect(app: &AppHandle, token: &str, link: &str) -> Result<NotionStatus, String> {
    let token = token.trim();
    if token.is_empty() {
        return Err("paste your integration's secret".into());
    }
    let id = parse_database_id(link).ok_or_else(|| NotionError::BadLink.to_string())?;
    // No background sync of a previous database may interleave with this one.
    let notion = app.state::<NotionState>();
    let _running = notion.running.lock().await;

    let client = Client::new(token);
    let database = client.database(&id).await.map_err(|e| e.to_string())?;
    // Fails early if the data source can't be read, before anything is saved.
    let fetched = client
        .fetch_tasks(&database.data_source_id)
        .await
        .map_err(|e| e.to_string())?;

    keyring_entry()?
        .set_password(token)
        .map_err(|e| format!("can't save the token in the keychain: {e}"))?;
    {
        let state = app.state::<AppState>();
        let repo = state.repo.lock().unwrap();
        for (key, value) in [
            (KEY_DATABASE_ID, database.id.as_str()),
            (KEY_DATA_SOURCE_ID, database.data_source_id.as_str()),
            (KEY_TITLE, database.title.as_str()),
        ] {
            repo.set_setting(key, value).map_err(|e| e.to_string())?;
        }
    }

    let result = store(app, fetched);
    finish(app, result);
    Ok(status(app))
}

/// Forgets the token and database, and removes the synced tasks.
pub async fn disconnect(app: &AppHandle) -> Result<NotionStatus, String> {
    // Wait for a running sync, so it can't write tasks back afterwards.
    let notion = app.state::<NotionState>();
    let _running = notion.running.lock().await;
    match keyring_entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => {}
        Err(e) => return Err(format!("can't remove the token from the keychain: {e}")),
    }
    {
        let state = app.state::<AppState>();
        let repo = state.repo.lock().unwrap();
        for key in [KEY_DATABASE_ID, KEY_DATA_SOURCE_ID, KEY_TITLE] {
            repo.delete_setting(key).map_err(|e| e.to_string())?;
        }
        repo.delete_source(SOURCE).map_err(|e| e.to_string())?;
    }
    *app.state::<NotionState>().last.lock().unwrap() = LastSync::default();
    refresh(app);
    emit_status(app);
    Ok(status(app))
}

/// Pulls the database's tasks into the local database. Does nothing when
/// Notion isn't connected; errors are kept in the status, not returned.
pub async fn sync(app: &AppHandle) -> NotionStatus {
    let notion = app.state::<NotionState>();
    let _running = notion.running.lock().await;

    let data_source = {
        let state = app.state::<AppState>();
        let repo = state.repo.lock().unwrap();
        repo.setting(KEY_DATA_SOURCE_ID).ok().flatten()
    };
    let Some(data_source) = data_source else {
        return status(app);
    };

    notion.last.lock().unwrap().syncing = true;
    emit_status(app);

    let result = match load_token() {
        Ok(token) => Client::new(token)
            .fetch_tasks(&data_source)
            .await
            .map_err(|e| e.to_string())
            .and_then(|fetched| store(app, fetched)),
        Err(e) => Err(e),
    };
    finish(app, result);
    status(app)
}

/// Writes fetched tasks; returns the property names they were read from.
fn store(app: &AppHandle, fetched: Fetched) -> Result<(Option<String>, Option<String>), String> {
    let state = app.state::<AppState>();
    state
        .repo
        .lock()
        .unwrap()
        .sync_source(SOURCE, &fetched.tasks, Utc::now())
        .map_err(|e| e.to_string())?;
    Ok((
        fetched.mapping.due.clone(),
        fetched.mapping.done_name().map(str::to_owned),
    ))
}

fn finish(app: &AppHandle, result: Result<(Option<String>, Option<String>), String>) {
    {
        let notion = app.state::<NotionState>();
        let mut last = notion.last.lock().unwrap();
        last.syncing = false;
        match result {
            Ok((due, done)) => {
                last.at = Some(Utc::now());
                last.error = None;
                last.due_property = due;
                last.done_property = done;
            }
            Err(e) => {
                eprintln!("notion sync failed: {e}");
                last.error = Some(e);
            }
        }
    }
    refresh(app);
    emit_status(app);
}

/// Syncs now and then every [`INTERVAL`].
pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(INTERVAL);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            sync(&app).await;
        }
    });
}
