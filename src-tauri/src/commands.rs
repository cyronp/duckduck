//! `#[tauri::command]` handlers: the frontend contract.
//!
//! Arguments use snake_case (`due_at`) to match the documented contract instead
//! of Tauri's default camelCase.

use std::collections::BTreeMap;

use chrono::{DateTime, Local, Utc};
use mascot_core::{display_order, NewTask, Task};
use mascot_notion::{Choice, FieldEdit};
use tauri::{AppHandle, Manager, State};

use crate::notion::{self, NotionStatus};
use crate::onboarding;
use crate::settings::{self, Settings};
use crate::state::{refresh, refresh_at, AppState, MascotState};
use crate::window;

type CmdResult<T> = Result<T, String>;

fn to_string(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// An optional RFC 3339 date from the page; blank means none.
fn parse_date(value: Option<String>, what: &str) -> CmdResult<Option<DateTime<Utc>>> {
    value
        .filter(|s| !s.trim().is_empty())
        .map(|s| DateTime::parse_from_rfc3339(&s).map(|d| d.with_timezone(&Utc)))
        .transpose()
        .map_err(|e| format!("invalid {what} date: {e}"))
}

/// A local task's fields as the add and edit forms send them.
fn task_fields(
    title: String,
    notes: Option<String>,
    start_at: Option<String>,
    due_at: Option<String>,
) -> CmdResult<NewTask> {
    Ok(NewTask {
        title,
        notes,
        start_at: parse_date(start_at, "start")?,
        due_at: parse_date(due_at, "due")?,
    })
}

fn get_task(app: &AppHandle, id: &str) -> CmdResult<Task> {
    app.state::<AppState>()
        .repo
        .lock()
        .unwrap()
        .get(id)
        .map_err(to_string)
}

#[tauri::command]
pub fn list_tasks(state: State<AppState>) -> CmdResult<Vec<Task>> {
    let tasks = state.repo.lock().unwrap().list().map_err(to_string)?;
    Ok(display_order(tasks, Local::now()))
}

#[tauri::command(rename_all = "snake_case")]
pub fn add_task(
    app: AppHandle,
    state: State<AppState>,
    title: String,
    notes: Option<String>,
    start_at: Option<String>,
    due_at: Option<String>,
) -> CmdResult<Task> {
    let new = task_fields(title, notes, start_at, due_at)?;
    let task = state
        .repo
        .lock()
        .unwrap()
        .add(new, Utc::now())
        .map_err(to_string)?;
    refresh(&app);
    Ok(task)
}

/// Replaces a local task's title, description and dates.
#[tauri::command(rename_all = "snake_case")]
pub fn update_task(
    app: AppHandle,
    state: State<AppState>,
    id: String,
    title: String,
    notes: Option<String>,
    start_at: Option<String>,
    due_at: Option<String>,
) -> CmdResult<Task> {
    let edit = task_fields(title, notes, start_at, due_at)?;
    let task = state
        .repo
        .lock()
        .unwrap()
        .update(&id, edit)
        .map_err(to_string)?;
    refresh(&app);
    Ok(task)
}

/// Saves edited fields of a Notion task to its page, then here.
#[tauri::command(rename_all = "snake_case")]
pub async fn edit_notion_task(app: AppHandle, id: String, edits: Vec<FieldEdit>) -> CmdResult<Task> {
    let task = get_task(&app, &id)?;
    if !notion::is_notion(&task.source) {
        return Err("this task isn't from Notion".into());
    }
    notion::edit(&app, &task, &edits).await
}

/// The options of the select, multi-select and status properties of the
/// Notion database task `id` comes from, by property name.
#[tauri::command(rename_all = "snake_case")]
pub async fn notion_options(app: AppHandle, id: String) -> CmdResult<BTreeMap<String, Vec<Choice>>> {
    let task = get_task(&app, &id)?;
    notion::options(&app, &task).await
}

/// Checks a task off, or back on. A Notion task is changed in Notion first,
/// and here only once Notion took it.
///
/// Async so the Notion request doesn't run on the main thread.
#[tauri::command(rename_all = "snake_case")]
pub async fn toggle_task(app: AppHandle, id: String) -> CmdResult<Task> {
    let task = get_task(&app, &id)?;
    if notion::is_notion(&task.source) {
        return notion::set_done(&app, &task, !task.is_done()).await;
    }
    let task = app
        .state::<AppState>()
        .repo
        .lock()
        .unwrap()
        .toggle(&id, Utc::now())
        .map_err(to_string)?;
    refresh(&app);
    Ok(task)
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_task(app: AppHandle, state: State<AppState>, id: String) -> CmdResult<()> {
    state.repo.lock().unwrap().delete(&id).map_err(to_string)?;
    refresh(&app);
    Ok(())
}

#[tauri::command]
pub fn get_mascot_state(state: State<AppState>) -> CmdResult<MascotState> {
    state.mascot_state().map_err(to_string)
}

/// Opens the task panel above the duck, whose top is `anchor_top` logical px
/// below the top of the duck widget.
///
/// Async on purpose: a sync command runs on the main thread, and creating a
/// window there deadlocks on Windows (it waits for the event loop it blocks).
#[tauri::command(rename_all = "snake_case")]
pub async fn open_panel(app: AppHandle, anchor_top: f64) {
    window::open_panel(&app, anchor_top);
}

/// Closes the task panel.
#[tauri::command]
pub fn close_panel(app: AppHandle) {
    window::close_panel(&app);
}

/// The duck has ducked under the taskbar for a nap: hides its window until a
/// reminder or the tray brings it back. Returns false if it can't nap now
/// (the task panel is open), and the page brings it back up.
#[tauri::command]
pub fn go_away(app: AppHandle) -> bool {
    let gone = window::go_away(&app);
    if gone {
        settings::set_nap_explained(&app);
    }
    gone
}

/// The duck was pointed at or clicked while announcing a reminder: it may nap
/// again, and the reminder leaves the chatbox a minute later.
#[tauri::command]
pub fn see_reminder(app: AppHandle, state: State<AppState>) {
    if let Some(ends) = state.see_announcement(Utc::now()) {
        refresh(&app);
        refresh_at(&app, ends);
    }
}

/// The widget's close button. The app keeps running in the tray.
#[tauri::command]
pub fn close_widget(window: tauri::WebviewWindow) {
    window::close(&window);
}

#[tauri::command]
pub fn notion_status(app: AppHandle) -> NotionStatus {
    notion::status(&app)
}

/// Checks an integration secret and a database link, saves them and syncs.
/// `database` is a link to the database or its id. With an empty `token`,
/// `reuse` names a connected database whose secret to use.
#[tauri::command(rename_all = "snake_case")]
pub async fn connect_notion(
    app: AppHandle,
    token: String,
    database: String,
    reuse: Option<String>,
) -> CmdResult<NotionStatus> {
    notion::connect(&app, &token, &database, reuse.as_deref()).await
}

/// Forgets a connected database's token and removes its synced tasks.
#[tauri::command(rename_all = "snake_case")]
pub async fn disconnect_notion(app: AppHandle, id: String) -> CmdResult<NotionStatus> {
    notion::disconnect(&app, &id).await
}

/// Opens a connected database in Notion. The link is built here from its id.
#[tauri::command(rename_all = "snake_case")]
pub fn open_notion_database(app: AppHandle, id: String) -> CmdResult<()> {
    let url = notion::database_url(&app, &id)?;
    tauri_plugin_opener::open_url(url, None::<&str>).map_err(to_string)
}

/// Syncs every connected database now. Failures are reported in the returned
/// status, on each database.
#[tauri::command]
pub async fn sync_notion(app: AppHandle) -> NotionStatus {
    notion::sync(&app).await
}

/// The language, whether the app opens at login, and the task list's view.
#[tauri::command]
pub fn get_settings(app: AppHandle) -> Settings {
    settings::get(&app)
}

/// Switches the language (`en` or `pt-BR`) of the duck, the panel and the tray.
#[tauri::command(rename_all = "snake_case")]
pub fn set_language(app: AppHandle, language: String) -> CmdResult<Settings> {
    settings::set_language(&app, &language)
}

/// Turns opening the app at login on or off.
#[tauri::command(rename_all = "snake_case")]
pub fn set_autostart(app: AppHandle, enabled: bool) -> CmdResult<Settings> {
    settings::set_autostart(&app, enabled)
}

/// After how many minutes without interaction the duck naps: 0 (never), 5,
/// 10, 15 or 30.
#[tauri::command(rename_all = "snake_case")]
pub fn set_idle_minutes(app: AppHandle, minutes: u32) -> CmdResult<Settings> {
    settings::set_idle_minutes(&app, minutes)
}

/// How long before a due date reminders go off, in minutes (1440, 120, 60,
/// 30, 15); empty for none.
#[tauri::command(rename_all = "snake_case")]
pub fn set_reminders(app: AppHandle, minutes: Vec<u32>) -> CmdResult<Settings> {
    settings::set_reminders(&app, &minutes)
}

/// Switches how the task panel lays out the list: `grouped`, `filters` or `agenda`.
#[tauri::command(rename_all = "snake_case")]
pub fn set_task_view(app: AppHandle, view: String) -> CmdResult<Settings> {
    settings::set_task_view(&app, &view)
}

/// Ends the first-run onboarding: it won't show again, and the duck comes out.
/// Async because it builds the duck's window: building one from a sync
/// command deadlocks on Windows and freezes the app, tray included.
#[tauri::command]
pub async fn finish_onboarding(app: AppHandle) {
    onboarding::finish(&app);
}

/// Opens a synced task where it came from (its Notion page). The link is built
/// here from the stored page id, so the page can't open arbitrary URLs.
#[tauri::command(rename_all = "snake_case")]
pub fn open_task_source(state: State<AppState>, id: String) -> CmdResult<()> {
    let task = state.repo.lock().unwrap().get(&id).map_err(to_string)?;
    let url = match (task.source.as_str(), task.external_id.as_deref()) {
        (source, Some(page_id)) if notion::is_notion(source) => mascot_notion::page_url(page_id),
        _ => return Err("this task wasn't synced from anywhere".into()),
    };
    tauri_plugin_opener::open_url(url, None::<&str>).map_err(to_string)
}

/// Work-area width and the widget's current spot, so the page can plan walks.
#[tauri::command]
pub fn get_stage(app: AppHandle) -> CmdResult<window::Stage> {
    window::stage(&app).ok_or_else(|| "the duck widget isn't open".to_string())
}

/// Walks the widget along the taskbar; returns the clamped x.
#[tauri::command]
pub fn move_widget(app: AppHandle, x: f64) -> f64 {
    window::move_to(&app, x)
}

/// Moves the widget anywhere over the work area: left edge at `x`, `lift` px
/// above the taskbar (while it's dragged, and as it falls back down). Returns
/// where it ended up after clamping.
#[tauri::command]
pub fn drag_widget(app: AppHandle, x: f64, lift: f64) -> window::Placed {
    window::drag_to(&app, x, lift)
}
