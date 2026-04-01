use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_shell::ShellExt;

const CHAT_URL: &str = "https://chat.nousresearch.com/";

fn shortcut_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "Option+Space"
    } else {
        "Alt+Space"
    }
}

fn main_window(app: &AppHandle) -> Result<tauri::WebviewWindow, String> {
    app.get_webview_window("main")
        .ok_or("Main window not found".to_string())
}

/// Toggle window visibility
#[tauri::command]
fn toggle_window(app: AppHandle) -> Result<(), String> {
    let window = main_window(&app)?;

    if window.is_visible().map_err(|e| e.to_string())? {
        hide_main_window(&app);
    } else {
        show_main_window(&app);
    }

    Ok(())
}

/// Show window
#[tauri::command]
fn show_window(app: AppHandle) -> Result<(), String> {
    let _ = main_window(&app)?;
    show_main_window(&app);
    Ok(())
}

/// Hide window
#[tauri::command]
fn hide_window(app: AppHandle) -> Result<(), String> {
    let _ = main_window(&app)?;
    hide_main_window(&app);
    Ok(())
}

/// Quit application
#[tauri::command]
fn quit_app(app: AppHandle) -> Result<(), String> {
    app.exit(0);
    Ok(())
}

#[tauri::command]
fn open_chat_external(app: AppHandle) -> Result<(), String> {
    #[allow(deprecated)]
    app.shell().open(CHAT_URL, None).map_err(|e| e.to_string())
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn hide_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

/// Main run function
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            toggle_window,
            show_window,
            hide_window,
            quit_app,
            open_chat_external
        ])
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_window_state::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let show_item = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
            let hide_item = MenuItem::with_id(app, "hide", "Hide Window", true, None::<&str>)?;
            let browser_item =
                MenuItem::with_id(app, "browser", "Open in Browser", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &hide_item, &browser_item, &quit_item])?;

            let tray_icon = app
                .default_window_icon()
                .ok_or("Default window icon is not available")?
                .clone();

            TrayIconBuilder::with_id("main-tray")
                .icon(tray_icon)
                .tooltip(format!("Nous Chat ({})", shortcut_label()))
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_main_window(app),
                    "hide" => hide_main_window(app),
                    "browser" => {
                        #[allow(deprecated)]
                        let _ = app.shell().open(CHAT_URL, None);
                    }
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
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            match window.is_visible() {
                                Ok(true) => hide_main_window(&app),
                                Ok(false) | Err(_) => show_main_window(&app),
                            }
                        }
                    }
                })
                .build(app)?;

            // Register shortcut with handler
            app.global_shortcut().on_shortcut(
                shortcut_label(),
                |app_handle, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        let _ = toggle_window(app_handle.clone());
                    }
                },
            )?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                // Prevent close, hide to tray instead
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
