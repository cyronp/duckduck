//! Tray icon, its context menu and click handling.

use mascot_core::Lang;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};

use crate::state::AppState;
use crate::{notion, window};

pub const TRAY_ID: &str = "main";

/// The context menu, worded in `lang`. Its handler is global, so a new menu
/// with the same ids keeps working.
fn menu(app: &AppHandle, lang: Lang) -> tauri::Result<Menu<tauri::Wry>> {
    let [show, sync, quit] = match lang {
        Lang::En => ["Show duck", "Sync Notion", "Quit"],
        Lang::PtBr => ["Mostrar pato", "Sincronizar com o Notion", "Sair"],
    };
    let open = MenuItem::with_id(app, "open", show, true, None::<&str>)?;
    let sync = MenuItem::with_id(app, "sync-notion", sync, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", quit, true, None::<&str>)?;
    Menu::with_items(app, &[&open, &sync, &quit])
}

/// Re-words the menu after the language changed.
pub fn set_language(app: &AppHandle, lang: Lang) -> tauri::Result<()> {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        tray.set_menu(Some(menu(app, lang)?))?;
    }
    Ok(())
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let menu = menu(app, app.state::<AppState>().lang())?;

    TrayIconBuilder::with_id(TRAY_ID)
        // The duck's head, not the whole duck of the app icon: the tray is
        // only 16 px at 100% scale, where the whole duck reads tiny. 32x32 is
        // the head's 16x16 sprite pixels at 2x, so 100% and 200% stay crisp.
        .icon(tauri::include_image!("icons/tray.png"))
        .tooltip("Task Mascot")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => window::open(app, true),
            // Does nothing until Notion is connected on the settings page.
            "sync-notion" => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    notion::sync(&app).await;
                });
            }
            // `exit` requests exit with Some(code), which main.rs lets through.
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                window::toggle(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

pub fn set_tooltip(app: &AppHandle, text: &str) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(text));
    }
}
