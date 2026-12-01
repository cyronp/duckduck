// Hide the console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod tray;
mod window;

use tauri::RunEvent;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_positioner::init())
        .manage(window::WindowState::default())
        .setup(|app| {
            tray::create(app.handle())?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Task Mascot")
        .run(|_app, event| {
            // Closing the last window requests exit with `code: None`; keep
            // running in the tray. `app.exit()` (the Quit item) passes Some(code).
            if let RunEvent::ExitRequested { code: None, api, .. } = event {
                api.prevent_exit();
            }
        });
}
