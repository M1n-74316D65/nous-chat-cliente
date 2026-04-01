// Tray module - System tray / Menu bar functionality
// This module provides additional tray-related utilities

use tauri::AppHandle;

/// Get tray tooltip text
pub fn get_tray_tooltip() -> String {
    "Nous Chat - Press Option+Space (Alt+Space) to show".to_string()
}

/// Show notification from tray
pub fn show_tray_notification(app: &AppHandle, title: &str, body: &str) {
    if let Err(e) = app.notification().notify(
        tauri_plugin_notification::NotificationBuilder::new()
            .title(title)
            .body(body)
            .icon("icon")
            .build()
            .unwrap_or_default()
    ) {
        eprintln!("Failed to show notification: {}", e);
    }
}
