//! Notion sync, for any number of databases ("connections"). Each keeps its
//! integration token in the OS keychain; the list of connections (with the
//! schema each was last read with) is JSON in the settings table. A
//! connection's tasks have the source `notion:<database id>`, so syncing or
//! removing one never touches another's.
//!
//! Pulls every 5 minutes, on demand from the settings or tray, and right after
//! connecting. Changes made in the app (checking off, editing fields) go to
//! Notion first, and the page Notion sends back is what gets stored.

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use std::time::Duration;

use chrono::{DateTime, Local, Utc};
use mascot_core::Task;
use mascot_notion::{
    edit_properties, parse_database_id, Choice, Client, Error as NotionError, Fetched, FieldEdit,
    Icon, Schema,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager};

use crate::state::{refresh, AppState};

/// The provider part of synced tasks' `source`.
const PROVIDER: &str = "notion";
const INTERVAL: Duration = Duration::from_secs(5 * 60);

const KEYRING_SERVICE: &str = "com.taskmascot.desktop";
/// The list of [`Connection`]s, as JSON.
const KEY_CONNECTIONS: &str = "notion.connections";

/// Where the one database lived before there could be several: its token
/// under this keychain user, the rest in these settings, its tasks under the
/// source `notion`. [`migrate`] moves it into the list.
const LEGACY_KEYRING_USER: &str = "notion-token";
const LEGACY_DATABASE_ID: &str = "notion.database_id";
const LEGACY_DATA_SOURCE_ID: &str = "notion.data_source_id";
const LEGACY_TITLE: &str = "notion.database_title";
const LEGACY_SCHEMA: &str = "notion.schema";

/// Emitted with a [`NotionStatus`] whenever it changes.
pub const NOTION_CHANGED: &str = "notion-changed";

/// One connected database, as saved.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Connection {
    /// The database's id, in dashed form.
    id: String,
    data_source_id: String,
    title: String,
    #[serde(default)]
    icon: Option<Icon>,
    /// Which properties hold what, and the options of selects and statuses,
    /// as of the last sync.
    #[serde(default)]
    schema: Option<Schema>,
}

/// The `source` of a connection's tasks.
fn source_of(id: &str) -> String {
    format!("{PROVIDER}:{id}")
}

/// Whether tasks of this source come from Notion.
pub fn is_notion(source: &str) -> bool {
    connection_id(source).is_some()
}

/// The connection a task's source belongs to.
fn connection_id(source: &str) -> Option<&str> {
    source.strip_prefix(PROVIDER)?.strip_prefix(':')
}

#[derive(Default)]
pub struct NotionState {
    /// Held for a whole sync, connect, disconnect or write, so none of them overlap.
    running: tokio::sync::Mutex<()>,
    /// By connection id.
    last: Mutex<HashMap<String, LastSync>>,
}

#[derive(Default, Clone)]
struct LastSync {
    syncing: bool,
    at: Option<DateTime<Utc>>,
    error: Option<String>,
}

/// What the settings page and the onboarding show.
#[derive(Debug, Clone, Serialize)]
pub struct NotionStatus {
    pub connections: Vec<ConnectionStatus>,
    /// Whether any of them is syncing.
    pub syncing: bool,
}

/// One connected database: what it is, how it's read, and how its sync went.
#[derive(Debug, Clone, Serialize)]
pub struct ConnectionStatus {
    pub id: String,
    pub title: String,
    pub icon: Option<Icon>,
    pub syncing: bool,
    pub last_sync: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    /// The properties tasks were read from in the last sync.
    pub due_property: Option<String>,
    pub done_property: Option<String>,
    /// Its tasks here: still open, of those past due, and done.
    pub open_tasks: usize,
    pub overdue_tasks: usize,
    pub done_tasks: usize,
}

pub fn status(app: &AppHandle) -> NotionStatus {
    let connections = connections(app);
    let last = app.state::<NotionState>().last.lock().unwrap().clone();
    let tasks = {
        let state = app.state::<AppState>();
        let repo = state.repo.lock().unwrap();
        repo.list().unwrap_or_default()
    };
    let now = Utc::now();
    let connections: Vec<ConnectionStatus> = connections
        .into_iter()
        .map(|c| {
            let source = source_of(&c.id);
            let mine = || tasks.iter().filter(|t| t.source == source);
            let open = || mine().filter(|t| !t.is_done());
            let last = last.get(&c.id).cloned().unwrap_or_default();
            let mapping = c.schema.as_ref().map(|s| &s.mapping);
            ConnectionStatus {
                syncing: last.syncing,
                last_sync: last.at,
                last_error: last.error,
                due_property: mapping.and_then(|m| m.due.clone()),
                done_property: mapping.and_then(|m| m.done_name().map(str::to_owned)),
                open_tasks: open().count(),
                overdue_tasks: open().filter(|t| t.due_at.is_some_and(|d| d < now)).count(),
                done_tasks: mine().filter(|t| t.is_done()).count(),
                id: c.id,
                title: c.title,
                icon: c.icon,
            }
        })
        .collect();
    NotionStatus {
        syncing: connections.iter().any(|c| c.syncing),
        connections,
    }
}

fn setting(app: &AppHandle, key: &str) -> Option<String> {
    let state = app.state::<AppState>();
    let repo = state.repo.lock().unwrap();
    repo.setting(key).ok().flatten()
}

fn connections(app: &AppHandle) -> Vec<Connection> {
    setting(app, KEY_CONNECTIONS)
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

fn connection(app: &AppHandle, id: &str) -> Result<Connection, String> {
    connections(app)
        .into_iter()
        .find(|c| c.id == id)
        .ok_or_else(|| "that Notion database isn't connected".into())
}

fn save_connections(app: &AppHandle, list: &[Connection]) -> Result<(), String> {
    let json = serde_json::to_string(list).map_err(|e| e.to_string())?;
    let state = app.state::<AppState>();
    let repo = state.repo.lock().unwrap();
    repo.set_setting(KEY_CONNECTIONS, &json).map_err(|e| e.to_string())
}

/// Changes the saved connection `id` (if it's still there).
fn update_connection(
    app: &AppHandle,
    id: &str,
    change: impl FnOnce(&mut Connection),
) -> Result<(), String> {
    let mut list = connections(app);
    if let Some(c) = list.iter_mut().find(|c| c.id == id) {
        change(c);
        save_connections(app, &list)?;
    }
    Ok(())
}

fn emit_status(app: &AppHandle) {
    let _ = app.emit(NOTION_CHANGED, status(app));
}

fn keyring_entry(user: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new(KEYRING_SERVICE, user)
        .map_err(|e| format!("can't open the system keychain: {e}"))
}

/// The keychain entry of connection `id`'s token.
fn token_entry(id: &str) -> Result<keyring::Entry, String> {
    keyring_entry(&format!("notion-token:{id}"))
}

fn load_token(id: &str) -> Result<String, String> {
    token_entry(id)?
        .get_password()
        .map_err(|e| format!("can't read the Notion token from the keychain: {e}"))
}

/// Checks a database and its token, saves the connection, then runs its first
/// sync. With `reuse` (a connected database's id) and no token, that
/// database's token is used. Connecting a database that's already connected
/// replaces its token.
pub async fn connect(
    app: &AppHandle,
    token: &str,
    link: &str,
    reuse: Option<&str>,
) -> Result<NotionStatus, String> {
    let id = parse_database_id(link).ok_or_else(|| NotionError::BadLink.to_string())?;
    let token = match (token.trim(), reuse) {
        ("", Some(other)) => load_token(other)?,
        ("", None) => return Err("paste your integration's secret".into()),
        (token, _) => token.to_owned(),
    };
    // No sync may interleave with this one.
    let notion = app.state::<NotionState>();
    let _running = notion.running.lock().await;

    let client = Client::new(&token);
    let database = client.database(&id).await.map_err(|e| e.to_string())?;
    // Fails early if the data source can't be read, before anything is saved.
    let fetched = client
        .fetch_tasks(&database.data_source_id)
        .await
        .map_err(|e| e.to_string())?;

    token_entry(&database.id)?
        .set_password(&token)
        .map_err(|e| format!("can't save the token in the keychain: {e}"))?;
    let mut list = connections(app);
    list.retain(|c| c.id != database.id);
    list.push(Connection {
        id: database.id.clone(),
        data_source_id: database.data_source_id,
        title: database.title,
        icon: database.icon,
        schema: None,
    });
    save_connections(app, &list)?;

    let result = store(app, &database.id, fetched);
    finish(app, &database.id, result);
    Ok(status(app))
}

/// Forgets connection `id`: its token, and its tasks here.
pub async fn disconnect(app: &AppHandle, id: &str) -> Result<NotionStatus, String> {
    // Wait for a running sync, so it can't write tasks back afterwards.
    let notion = app.state::<NotionState>();
    let _running = notion.running.lock().await;
    match token_entry(id)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => {}
        Err(e) => return Err(format!("can't remove the token from the keychain: {e}")),
    }
    let mut list = connections(app);
    list.retain(|c| c.id != id);
    save_connections(app, &list)?;
    {
        let state = app.state::<AppState>();
        let repo = state.repo.lock().unwrap();
        repo.delete_source(&source_of(id)).map_err(|e| e.to_string())?;
    }
    notion.last.lock().unwrap().remove(id);
    refresh(app);
    emit_status(app);
    Ok(status(app))
}

/// Pulls every connected database's tasks, one after the other. Errors are
/// kept in each one's status, not returned.
pub async fn sync(app: &AppHandle) -> NotionStatus {
    let notion = app.state::<NotionState>();
    let _running = notion.running.lock().await;

    for c in connections(app) {
        notion
            .last
            .lock()
            .unwrap()
            .entry(c.id.clone())
            .or_default()
            .syncing = true;
        emit_status(app);
        let result = pull(app, &c).await;
        finish(app, &c.id, result);
    }
    status(app)
}

/// Refreshes a database's title and icon (they may have changed in Notion),
/// then pulls its tasks.
async fn pull(app: &AppHandle, c: &Connection) -> Result<(), String> {
    let client = Client::new(load_token(&c.id)?);
    let database = client.database(&c.id).await.map_err(|e| e.to_string())?;
    update_connection(app, &c.id, |saved| {
        saved.title = database.title;
        saved.icon = database.icon;
        saved.data_source_id = database.data_source_id.clone();
    })?;
    let fetched = client
        .fetch_tasks(&database.data_source_id)
        .await
        .map_err(|e| e.to_string())?;
    store(app, &c.id, fetched)
}

/// Writes a connection's fetched tasks and the schema they were read with.
fn store(app: &AppHandle, id: &str, fetched: Fetched) -> Result<(), String> {
    {
        let state = app.state::<AppState>();
        state
            .repo
            .lock()
            .unwrap()
            .sync_source(&source_of(id), &fetched.tasks, Utc::now())
            .map_err(|e| e.to_string())?;
    }
    update_connection(app, id, |c| c.schema = Some(fetched.schema))
}

fn finish(app: &AppHandle, id: &str, result: Result<(), String>) {
    {
        let notion = app.state::<NotionState>();
        let mut all = notion.last.lock().unwrap();
        let last = all.entry(id.to_owned()).or_default();
        last.syncing = false;
        match result {
            Ok(()) => {
                last.at = Some(Utc::now());
                last.error = None;
            }
            Err(e) => {
                eprintln!("notion sync of {id} failed: {e}");
                last.error = Some(e);
            }
        }
    }
    refresh(app);
    emit_status(app);
}

/// A connection's schema as of its last sync, or read from Notion (and kept)
/// if there is none yet.
async fn schema(app: &AppHandle, client: &Client, c: &Connection) -> Result<Schema, String> {
    if let Some(schema) = &c.schema {
        return Ok(schema.clone());
    }
    let schema = client
        .schema(&c.data_source_id)
        .await
        .map_err(|e| e.to_string())?;
    let saved = schema.clone();
    update_connection(app, &c.id, |c| c.schema = Some(saved))?;
    Ok(schema)
}

/// The connection a synced task belongs to.
fn connection_of(app: &AppHandle, task: &Task) -> Result<Connection, String> {
    let id = connection_id(&task.source).ok_or("this task isn't from Notion")?;
    connection(app, id)
}

/// Writes to a synced task's page, then stores the page as Notion sends it
/// back. `properties` builds the update from its database's schema.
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

    let c = connection_of(app, task)?;
    let client = Client::new(load_token(&c.id)?);
    let schema = schema(app, &client, &c).await?;
    let update = properties(&schema).map_err(|e| e.to_string())?;
    let page = client
        .update_page(page_id, update)
        .await
        .map_err(|e| e.to_string())?;

    let remote = schema.mapping.to_remote(&page, &Local);
    let task = {
        let state = app.state::<AppState>();
        let repo = state.repo.lock().unwrap();
        repo.upsert_synced(&task.source, &remote, Utc::now())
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

/// The options of the select, multi-select and status properties of a synced
/// task's database, by property name, for the edit form.
pub async fn options(app: &AppHandle, task: &Task) -> Result<BTreeMap<String, Vec<Choice>>, String> {
    let c = connection_of(app, task)?;
    if let Some(schema) = &c.schema {
        return Ok(schema.options.clone());
    }
    let client = Client::new(load_token(&c.id)?);
    Ok(schema(app, &client, &c).await?.options)
}

/// The link of connection `id`'s database.
pub fn database_url(app: &AppHandle, id: &str) -> Result<String, String> {
    Ok(mascot_notion::page_url(&connection(app, id)?.id))
}

/// Moves the one database of older versions into the list of connections:
/// its token to its own keychain entry, its tasks to its own source. Leaves
/// everything as it was if the token can't be moved, to try again next start.
pub fn migrate(app: &AppHandle) {
    let Some(data_source_id) = setting(app, LEGACY_DATA_SOURCE_ID) else {
        return;
    };
    let id = setting(app, LEGACY_DATABASE_ID).unwrap_or_else(|| data_source_id.clone());
    if let Err(e) = move_legacy_token(&id) {
        eprintln!("can't move the Notion token to its new place yet: {e}");
        return;
    }
    let mut list = connections(app);
    if !list.iter().any(|c| c.id == id) {
        list.push(Connection {
            id: id.clone(),
            data_source_id,
            title: setting(app, LEGACY_TITLE).unwrap_or_else(|| "Notion".into()),
            icon: None,
            schema: setting(app, LEGACY_SCHEMA).and_then(|json| serde_json::from_str(&json).ok()),
        });
    }
    let result = save_connections(app, &list).and_then(|()| {
        let state = app.state::<AppState>();
        let repo = state.repo.lock().unwrap();
        repo.rename_source(PROVIDER, &source_of(&id))
            .map_err(|e| e.to_string())?;
        for key in [LEGACY_DATABASE_ID, LEGACY_DATA_SOURCE_ID, LEGACY_TITLE, LEGACY_SCHEMA] {
            repo.delete_setting(key).map_err(|e| e.to_string())?;
        }
        Ok(())
    });
    if let Err(e) = result {
        eprintln!("can't move the Notion database to the new list: {e}");
    }
}

fn move_legacy_token(id: &str) -> Result<(), String> {
    let legacy = keyring_entry(LEGACY_KEYRING_USER)?;
    match legacy.get_password() {
        Ok(token) => {
            token_entry(id)?
                .set_password(&token)
                .map_err(|e| e.to_string())?;
            match legacy.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
                Err(e) => Err(e.to_string()),
            }
        }
        // Nothing to move: the connection shows up and asks for it on its first sync.
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_name_their_database() {
        assert_eq!(source_of("db1"), "notion:db1");
        assert_eq!(connection_id("notion:db1"), Some("db1"));
        assert!(is_notion("notion:db1"));
        assert!(!is_notion("local"));
        // The old shared source is migrated away; it names no database.
        assert!(!is_notion("notion"));
        assert!(!is_notion("notionx:db1"));
    }
}
