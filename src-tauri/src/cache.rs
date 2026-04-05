use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// Lightweight, non-secret session cache persisted to disk.
/// Stores timing markers so the app can skip the loading overlay
/// when the embedded site was recently active.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionCache {
    pub last_connected: u64,
    pub last_url: Option<String>,
    pub session_active: bool,
    pub cache_version: u32,
}

impl Default for SessionCache {
    fn default() -> Self {
        Self {
            last_connected: 0,
            last_url: None,
            session_active: false,
            cache_version: 1,
        }
    }
}

pub struct CacheManager {
    data: SessionCache,
    path: PathBuf,
}

impl CacheManager {
    /// Load or create cache from the app data directory.
    pub fn new(app: &AppHandle) -> Result<Self, String> {
        let app_dir = app
            .path()
            .app_data_dir()
            .map_err(|e| format!("Failed to get app data dir: {}", e))?;

        let cache_dir = app_dir.join("cache");
        std::fs::create_dir_all(&cache_dir)
            .map_err(|e| format!("Failed to create cache dir: {}", e))?;

        let path = cache_dir.join("session_cache.json");
        let data = if path.exists() {
            let contents = std::fs::read_to_string(&path)
                .map_err(|e| format!("Failed to read cache: {}", e))?;
            serde_json::from_str(&contents).unwrap_or_default()
        } else {
            SessionCache::default()
        };

        Ok(CacheManager { data, path })
    }

    /// Return current cache data.
    pub fn get(&self) -> &SessionCache {
        &self.data
    }

    /// Overwrite cache and flush to disk.
    pub fn update(&mut self, data: SessionCache) -> Result<(), String> {
        self.data = data;
        self.flush()
    }

    /// Delete cache file from disk and reset to defaults.
    pub fn clear(&mut self) -> Result<(), String> {
        self.data = SessionCache::default();
        if self.path.exists() {
            std::fs::remove_file(&self.path)
                .map_err(|e| format!("Failed to delete cache file: {}", e))?;
        }
        Ok(())
    }

    fn flush(&self) -> Result<(), String> {
        let json = serde_json::to_string_pretty(&self.data)
            .map_err(|e| format!("Failed to serialize cache: {}", e))?;
        std::fs::write(&self.path, json).map_err(|e| format!("Failed to write cache: {}", e))
    }
}

/// Tauri command: read the current session cache
#[tauri::command]
pub fn get_session_cache(app: AppHandle) -> Result<SessionCache, String> {
    let manager = CacheManager::new(&app)?;
    Ok(manager.get().clone())
}

/// Tauri command: write session cache to disk
#[tauri::command]
pub fn save_session_cache(data: SessionCache, app: AppHandle) -> Result<(), String> {
    let mut manager = CacheManager::new(&app)?;
    manager.update(data)
}

/// Tauri command: delete session cache
#[tauri::command]
pub fn clear_session_cache(app: AppHandle) -> Result<(), String> {
    let mut manager = CacheManager::new(&app)?;
    manager.clear()
}
