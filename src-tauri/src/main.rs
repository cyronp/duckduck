// Hide the console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod background;
mod busy;
mod commands;
mod notion;
mod onboarding;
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
            commands::go_away,
            commands::see_reminder,
            commands::notion_status,
            commands::connect_notion,
            commands::disconnect_notion,
            commands::sync_notion,
            commands::open_notion_database,
            commands::get_settings,
            commands::set_language,
            commands::set_autostart,
            commands::set_task_view,
            commands::set_idle_minutes,
            commands::set_reminders,
            commands::finish_onboarding,
            commands::open_task_source,
            commands::get_stage,
            commands::move_widget,
            commands::drag_widget,
        ])
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            // Debug builds can run on a throwaway database (for trying things
            // out, or screenshots) without touching the installed app's.
            #[cfg(debug_assertions)]
            let dir = std::env::var_os("DUCKDUCK_DATA_DIR").map_or(dir, Into::into);
            std::fs::create_dir_all(&dir)?;
            app.manage(state::AppState::open(&dir.join("tasks.db"))?);
            tray::create(app.handle())?;
            // The first run starts with the onboarding, which brings the duck
            // out when it's done. After that the duck shows at once, without
            // stealing focus.
            if onboarding::needed(app.handle()) {
                onboarding::open(app.handle())?;
            } else {
                window::open(app.handle(), false);
            }
            // The first tick fires immediately: tooltip and toasts are current at startup.
            background::spawn(app.handle().clone());
            // Brings an older version's one database into the list of
            // connections, then syncs them at startup and every few minutes.
            notion::migrate(app.handle());
            notion::spawn(app.handle().clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Duck Duck")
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
