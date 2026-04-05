// Settings module - Persistent user preferences
// Provides settings storage, loading, and management

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// Available global hotkey presets
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum HotkeyPreset {
    OptionSpace,   // macOS: Option+Space, Windows/Linux: Alt+Space
    F12,           // F12 key
    CmdShiftSpace, // Cmd/Ctrl+Shift+Space
    CmdOptionC,    // Cmd/Ctrl+Option/Alt+C
}

impl Default for HotkeyPreset {
    fn default() -> Self {
        HotkeyPreset::OptionSpace
    }
}

impl HotkeyPreset {
    /// Get the human-readable description
    pub fn description(&self) -> String {
        match self {
            HotkeyPreset::OptionSpace => {
                if cfg!(target_os = "macos") {
                    "Option+Space".to_string()
                } else {
                    "Alt+Space".to_string()
                }
            }
            HotkeyPreset::F12 => "F12".to_string(),
            HotkeyPreset::CmdShiftSpace => {
                if cfg!(target_os = "macos") {
                    "Cmd+Shift+Space".to_string()
                } else {
                    "Ctrl+Shift+Space".to_string()
                }
            }
            HotkeyPreset::CmdOptionC => {
                if cfg!(target_os = "macos") {
                    "Cmd+Option+C".to_string()
                } else {
                    "Ctrl+Alt+C".to_string()
                }
            }
        }
    }

    /// Get the shortcut string for Tauri's global shortcut
    pub fn shortcut_string(&self) -> String {
        match self {
            HotkeyPreset::OptionSpace => {
                if cfg!(target_os = "macos") {
                    "Option+Space".to_string()
                } else {
                    "Alt+Space".to_string()
                }
            }
            HotkeyPreset::F12 => "F12".to_string(),
            HotkeyPreset::CmdShiftSpace => {
                if cfg!(target_os = "macos") {
                    "Command+Shift+Space".to_string()
                } else {
                    "Control+Shift+Space".to_string()
                }
            }
            HotkeyPreset::CmdOptionC => {
                if cfg!(target_os = "macos") {
                    "Command+Option+C".to_string()
                } else {
                    "Control+Alt+C".to_string()
                }
            }
        }
    }
}

/// User settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// Global hotkey preset
    pub hotkey_preset: HotkeyPreset,
    /// Hide window when it loses focus
    pub hide_on_blur: bool,
    /// Start app on system login
    pub start_on_login: bool,
    /// Window position and size persistence
    pub remember_window_position: bool,
    /// Cache session data for faster reconnects
    #[serde(default = "default_true")]
    pub session_cache_enabled: bool,
}

fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            hotkey_preset: HotkeyPreset::default(),
            hide_on_blur: false,
            start_on_login: false,
            remember_window_position: true,
            session_cache_enabled: true,
        }
    }
}

/// Settings manager handles persistence
pub struct SettingsManager {
    settings: Settings,
    path: PathBuf,
}

impl SettingsManager {
    /// Initialize settings manager and load existing settings
    pub fn new(app_handle: &AppHandle) -> Result<Self, String> {
        let app_dir = app_handle
            .path()
            .app_data_dir()
            .map_err(|e| format!("Failed to get app data dir: {}", e))?;

        std::fs::create_dir_all(&app_dir)
            .map_err(|e| format!("Failed to create app data dir: {}", e))?;

        let path = app_dir.join("settings.json");
        let settings = Self::load_from_disk(&path)?;

        Ok(SettingsManager { settings, path })
    }

    /// Load settings from disk or return defaults
    fn load_from_disk(path: &PathBuf) -> Result<Settings, String> {
        if !path.exists() {
            return Ok(Settings::default());
        }

        let contents = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read settings file: {}", e))?;

        serde_json::from_str(&contents).map_err(|e| format!("Failed to parse settings: {}", e))
    }

    /// Get current settings
    pub fn get(&self) -> &Settings {
        &self.settings
    }

    /// Update settings and save to disk
    pub fn update(&mut self, settings: Settings) -> Result<(), String> {
        self.settings = settings;
        self.save()
    }

    /// Save current settings to disk
    pub fn save(&self) -> Result<(), String> {
        let json = serde_json::to_string_pretty(&self.settings)
            .map_err(|e| format!("Failed to serialize settings: {}", e))?;

        std::fs::write(&self.path, json)
            .map_err(|e| format!("Failed to write settings file: {}", e))
    }
}

/// Tauri command: Get current settings
#[tauri::command]
pub fn get_settings(app_handle: AppHandle) -> Result<Settings, String> {
    let manager = SettingsManager::new(&app_handle)?;
    Ok(manager.get().clone())
}

/// Tauri command: Save settings
#[tauri::command]
pub fn save_settings(settings: Settings, app_handle: AppHandle) -> Result<(), String> {
    let mut manager = SettingsManager::new(&app_handle)?;
    manager.update(settings)
}
