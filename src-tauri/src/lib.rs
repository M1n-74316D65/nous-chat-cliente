use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_shell::ShellExt;

mod cache;
mod settings;
use cache::{clear_session_cache, get_session_cache, save_session_cache};
use settings::{get_settings, save_settings, HotkeyPreset, Settings, SettingsManager};

const CHAT_URL: &str = "https://chat.nousresearch.com/";

/// Get the main window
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

/// Open chat in external browser
#[tauri::command]
fn open_chat_external(app: AppHandle) -> Result<(), String> {
    #[allow(deprecated)]
    app.shell().open(CHAT_URL, None).map_err(|e| e.to_string())
}

/// Register or update the global hotkey
fn register_hotkey(app: &AppHandle, shortcut_str: &str) -> Result<(), String> {
    app.global_shortcut()
        .on_shortcut(shortcut_str, |_app_handle, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                let _ = toggle_window(_app_handle.clone());
            }
        })
        .map_err(|e| format!("Failed to register hotkey: {}", e))?;

    Ok(())
}

/// Update hotkey from settings
#[tauri::command]
fn update_hotkey(app: AppHandle, preset: HotkeyPreset) -> Result<(), String> {
    let shortcut = preset.shortcut_string();

    // Unregister old hotkey if needed (Tauri v2 handles this automatically when re-registering)
    // Register new hotkey
    register_hotkey(&app, &shortcut)?;

    // Update settings
    let mut manager = SettingsManager::new(&app)?;
    let mut settings = manager.get().clone();
    settings.hotkey_preset = preset;
    manager.update(settings)?;

    Ok(())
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

/// Get tray tooltip with current hotkey
fn get_tray_tooltip(settings: &Settings) -> String {
    format!("Nous Chat ({})", settings.hotkey_preset.description())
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
            open_chat_external,
            get_settings,
            save_settings,
            update_hotkey,
            get_session_cache,
            save_session_cache,
            clear_session_cache
        ])
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_window_state::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // Load settings
            let settings_manager = SettingsManager::new(app.handle())?;
            let settings = settings_manager.get().clone();
            let shortcut_str = settings.hotkey_preset.shortcut_string();

            // Build tray menu
            let show_item = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
            let hide_item = MenuItem::with_id(app, "hide", "Hide Window", true, None::<&str>)?;
            let browser_item =
                MenuItem::with_id(app, "browser", "Open in Browser", true, None::<&str>)?;
            let settings_item =
                MenuItem::with_id(app, "settings", "Settings...", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(
                app,
                &[
                    &show_item,
                    &hide_item,
                    &settings_item,
                    &browser_item,
                    &quit_item,
                ],
            )?;

            let tray_icon = app
                .default_window_icon()
                .ok_or("Default window icon is not available")?
                .clone();

            TrayIconBuilder::with_id("main-tray")
                .icon(tray_icon)
                .tooltip(get_tray_tooltip(&settings))
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_main_window(app),
                    "hide" => hide_main_window(app),
                    "settings" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.emit("show-settings", ());
                        }
                    }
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
                                Ok(true) => hide_main_window(app),
                                Ok(false) | Err(_) => show_main_window(app),
                            }
                        }
                    }
                })
                .build(app)?;

            // Register global hotkey from settings
            register_hotkey(app.handle(), &shortcut_str)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            match event {
                tauri::WindowEvent::CloseRequested { api, .. } => {
                    // Prevent close, hide to tray instead
                    api.prevent_close();
                    let _ = window.hide();
                }
                tauri::WindowEvent::Focused(is_focused) => {
                    // Handle hide on blur if enabled
                    if !is_focused {
                        if let Ok(manager) = SettingsManager::new(window.app_handle()) {
                            if manager.get().hide_on_blur {
                                let _ = window.hide();
                            }
                        }
                    }
                }
                _ => {}
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
