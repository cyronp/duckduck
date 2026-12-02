// Hide the console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod background;
mod commands;
mod notion;
mod settings;
mod state;
mod tray;
mod window;

use tauri::{Manager, RunEvent};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        // Opens the app at login, when turned on in the settings.
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .manage(window::WindowState::default())
        .manage(notion::NotionState::default())
        .invoke_handler(tauri::generate_handler![
            commands::list_tasks,
            commands::add_task,
            commands::update_task,
            commands::toggle_task,
            commands::edit_notion_task,
            commands::notion_options,
            commands::delete_task,
            commands::get_mascot_state,
            commands::open_panel,
            commands::close_panel,
            commands::close_widget,
            commands::notion_status,
            commands::connect_notion,
            commands::disconnect_notion,
            commands::sync_notion,
            commands::get_settings,
            commands::set_language,
            commands::set_autostart,
            commands::set_task_view,
            commands::open_task_source,
            commands::get_stage,
            commands::move_widget,
            commands::drag_widget,
        ])
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            app.manage(state::AppState::open(&dir.join("tasks.db"))?);
            tray::create(app.handle())?;
            // The duck widget is always shown; open it without stealing focus.
            window::open(app.handle(), false);
            // The first tick fires immediately: tooltip and toasts are current at startup.
            background::spawn(app.handle().clone());
            // Syncs at startup (if connected), then every few minutes.
            notion::spawn(app.handle().clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Task Mascot")
        .run(|_app, event| {
            // Closing the last window requests exit with `code: None`; keep
            // running in the tray. `app.exit()` (the Quit item) passes Some(code).
            if let RunEvent::ExitRequested {
                code: None, api, ..
            } = event
            {
                api.prevent_exit();
            }
        });
}
