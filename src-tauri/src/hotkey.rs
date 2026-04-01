// Hotkey module - Global shortcut handling
// Provides utilities for global hotkey management

use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

/// Get the platform-specific hotkey
pub fn get_hotkey() -> Shortcut {
    if cfg!(target_os = "macos") {
        // Option+Space on macOS
        Shortcut::new(
            Some(tauri_plugin_global_shortcut::Modifiers::OPTION),
            tauri_plugin_global_shortcut::Code::Space
        )
    } else {
        // Alt+Space on Windows/Linux
        Shortcut::new(
            Some(tauri_plugin_global_shortcut::Modifiers::ALT),
            tauri_plugin_global_shortcut::Code::Space
        )
    }
}

/// Get human-readable hotkey description
pub fn get_hotkey_description() -> String {
    if cfg!(target_os = "macos") {
        "Option+Space".to_string()
    } else {
        "Alt+Space".to_string()
    }
}

/// Check if hotkey is registered
pub fn is_hotkey_registered(app: &AppHandle) -> bool {
    let hotkey = get_hotkey();
    app.global_shortcut()
        .is_registered(hotkey)
        .unwrap_or(false)
}
