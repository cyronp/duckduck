//! `#[tauri::command]` handlers: the frontend contract.
//!
//! Arguments use snake_case (`due_at`) to match the documented contract instead
//! of Tauri's default camelCase.

use chrono::{DateTime, Local, Utc};
use mascot_core::{display_order, NewTask, Task};
use tauri::{AppHandle, State};

use crate::notion::{self, NotionStatus};
use crate::state::{refresh, AppState, MascotState};
use crate::window;

type CmdResult<T> = Result<T, String>;

fn to_string(e: impl std::fmt::Display) -> String {
    e.to_string()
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
    due_at: Option<String>,
) -> CmdResult<Task> {
    let due_at = due_at
        .filter(|s| !s.trim().is_empty())
        .map(|s| DateTime::parse_from_rfc3339(&s).map(|d| d.with_timezone(&Utc)))
        .transpose()
        .map_err(|e| format!("invalid due date: {e}"))?;
    let new = NewTask {
        title,
        notes: None,
        due_at,
    };
    let task = state
        .repo
        .lock()
        .unwrap()
        .add(new, Utc::now())
        .map_err(to_string)?;
    refresh(&app);
    Ok(task)
}

#[tauri::command(rename_all = "snake_case")]
pub fn toggle_task(app: AppHandle, state: State<AppState>, id: String) -> CmdResult<Task> {
    let task = state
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

/// Opens the task panel above the chatbox, whose top is `bubble_top` logical
/// px below the top of the duck widget.
///
/// Async on purpose: a sync command runs on the main thread, and creating a
/// window there deadlocks on Windows (it waits for the event loop it blocks).
#[tauri::command(rename_all = "snake_case")]
pub async fn open_panel(app: AppHandle, bubble_top: f64) {
    window::open_panel(&app, bubble_top);
}

/// Closes the task panel.
#[tauri::command]
pub fn close_panel(app: AppHandle) {
    window::close_panel(&app);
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

/// Checks the integration secret and database link, saves them and syncs.
/// `database` is a link to the database or its id.
#[tauri::command(rename_all = "snake_case")]
pub async fn connect_notion(
    app: AppHandle,
    token: String,
    database: String,
) -> CmdResult<NotionStatus> {
    notion::connect(&app, &token, &database).await
}

/// Forgets the token and removes the synced tasks.
#[tauri::command]
pub async fn disconnect_notion(app: AppHandle) -> CmdResult<NotionStatus> {
    notion::disconnect(&app).await
}

/// Syncs now. A failure is reported in the returned status's `last_error`.
#[tauri::command]
pub async fn sync_notion(app: AppHandle) -> NotionStatus {
    notion::sync(&app).await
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
