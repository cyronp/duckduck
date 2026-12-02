//! Notion sync: the integration token lives in the OS keychain, the database
//! ids and its last schema in the settings table. Pulls every 5 minutes, on
//! demand from the panel or tray, and right after connecting. Changes made in
//! the app (checking off, editing fields) go to Notion first, and the page
//! Notion sends back is what gets stored.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Duration;

use chrono::{DateTime, Local, Utc};
use mascot_core::Task;
use mascot_notion::{
    edit_properties, parse_database_id, Choice, Client, Error as NotionError, Fetched, FieldEdit,
    Schema,
};
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager};

use crate::state::{refresh, AppState};

/// `Task::source` of synced tasks.
pub const SOURCE: &str = "notion";
const INTERVAL: Duration = Duration::from_secs(5 * 60);

const KEYRING_SERVICE: &str = "com.taskmascot.desktop";
const KEYRING_USER: &str = "notion-token";

const KEY_DATABASE_ID: &str = "notion.database_id";
const KEY_DATA_SOURCE_ID: &str = "notion.data_source_id";
const KEY_TITLE: &str = "notion.database_title";
/// The [`Schema`] of the last sync, as JSON: which properties hold what, and
/// the options of select and status properties.
const KEY_SCHEMA: &str = "notion.schema";

/// Emitted with a [`NotionStatus`] whenever it changes.
pub const NOTION_CHANGED: &str = "notion-changed";

#[derive(Default)]
pub struct NotionState {
    /// Held for a whole sync or write, so none of them overlap.
    running: tokio::sync::Mutex<()>,
    last: Mutex<LastSync>,
}

#[derive(Default, Clone)]
struct LastSync {
    syncing: bool,
    at: Option<DateTime<Utc>>,
    error: Option<String>,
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
    let mapping = stored_schema(app).map(|s| s.mapping);
    let last = app.state::<NotionState>().last.lock().unwrap().clone();
    NotionStatus {
        connected: setting(app, KEY_DATA_SOURCE_ID).is_some(),
        database_title: setting(app, KEY_TITLE),
        syncing: last.syncing,
        last_sync: last.at,
        last_error: last.error,
        due_property: mapping.as_ref().and_then(|m| m.due.clone()),
        done_property: mapping
            .as_ref()
            .and_then(|m| m.done_name().map(str::to_owned)),
    }
}

fn setting(app: &AppHandle, key: &str) -> Option<String> {
    let state = app.state::<AppState>();
    let repo = state.repo.lock().unwrap();
    repo.setting(key).ok().flatten()
}

fn stored_schema(app: &AppHandle) -> Option<Schema> {
    serde_json::from_str(&setting(app, KEY_SCHEMA)?).ok()
}

fn save_schema(app: &AppHandle, schema: &Schema) -> Result<(), String> {
    let json = serde_json::to_string(schema).map_err(|e| e.to_string())?;
    let state = app.state::<AppState>();
    let repo = state.repo.lock().unwrap();
    repo.set_setting(KEY_SCHEMA, &json).map_err(|e| e.to_string())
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
        for key in [KEY_DATABASE_ID, KEY_DATA_SOURCE_ID, KEY_TITLE, KEY_SCHEMA] {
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

    let Some(data_source) = setting(app, KEY_DATA_SOURCE_ID) else {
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

/// Writes fetched tasks and the schema they were read with.
fn store(app: &AppHandle, fetched: Fetched) -> Result<(), String> {
    {
        let state = app.state::<AppState>();
        state
            .repo
            .lock()
            .unwrap()
            .sync_source(SOURCE, &fetched.tasks, Utc::now())
            .map_err(|e| e.to_string())?;
    }
    save_schema(app, &fetched.schema)
}

fn finish(app: &AppHandle, result: Result<(), String>) {
    {
        let notion = app.state::<NotionState>();
        let mut last = notion.last.lock().unwrap();
        last.syncing = false;
        match result {
            Ok(()) => {
                last.at = Some(Utc::now());
                last.error = None;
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

/// The schema of the last sync, or read from Notion (and kept) if there is
/// none yet.
async fn schema(app: &AppHandle, client: &Client, data_source: &str) -> Result<Schema, String> {
    if let Some(schema) = stored_schema(app) {
        return Ok(schema);
    }
    let schema = client.schema(data_source).await.map_err(|e| e.to_string())?;
    save_schema(app, &schema)?;
    Ok(schema)
}

/// Writes to a synced task's page, then stores the page as Notion sends it
/// back. `properties` builds the update from the database's schema.
async fn write(
    app: &AppHandle,
    task: &Task,
    properties: impl FnOnce(&Schema) -> Result<Value, NotionError>,
) -> Result<Task, String> {
    let page_id = task
        .external_id
        .as_deref()
        .ok_or("this task has no Notion page")?;
    // Waits for a running sync: one that read the page before this write
    // would store its old state afterwards.
    let notion = app.state::<NotionState>();
    let _running = notion.running.lock().await;

    let data_source = setting(app, KEY_DATA_SOURCE_ID).ok_or("Notion isn't connected")?;
    let client = Client::new(load_token()?);
    let schema = schema(app, &client, &data_source).await?;
    let update = properties(&schema).map_err(|e| e.to_string())?;
    let page = client
        .update_page(page_id, update)
        .await
        .map_err(|e| e.to_string())?;

    let remote = schema.mapping.to_remote(&page, &Local);
    let task = {
        let state = app.state::<AppState>();
        let repo = state.repo.lock().unwrap();
        repo.upsert_synced(SOURCE, &remote, Utc::now())
            .map_err(|e| e.to_string())?
    };
    refresh(app);
    Ok(task)
}

/// Checks a synced task off in Notion (or back on), then here.
pub async fn set_done(app: &AppHandle, task: &Task, done: bool) -> Result<Task, String> {
    write(app, task, |schema| schema.mapping.done_properties(done)).await
}

/// Saves edited fields of a synced task to Notion, then here.
pub async fn edit(app: &AppHandle, task: &Task, edits: &[FieldEdit]) -> Result<Task, String> {
    if edits.is_empty() {
        return Ok(task.clone());
    }
    write(app, task, |_| edit_properties(edits)).await
}

/// The options of the database's select, multi-select and status
/// properties, by property name, for the edit form.
pub async fn options(app: &AppHandle) -> Result<BTreeMap<String, Vec<Choice>>, String> {
    if let Some(schema) = stored_schema(app) {
        return Ok(schema.options);
    }
    let data_source = setting(app, KEY_DATA_SOURCE_ID).ok_or("Notion isn't connected")?;
    Ok(schema(app, &Client::new(load_token()?), &data_source).await?.options)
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
