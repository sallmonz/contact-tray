use contact_tray_core::config::AppConfig;
use contact_tray_core::library::Library;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use std::time::Instant;
use tauri_plugin_global_shortcut::Shortcut;

/// Managed Tauri state shared by all commands.
pub struct SharedState {
    pub config_dir: PathBuf,
    pub config: Mutex<AppConfig>,
    pub library: Mutex<Option<Library>>,
    /// True while a native dialog is open, so the window is not auto-hidden on blur.
    pub dialog_open: AtomicBool,
    /// The hotkey currently registered with the OS, if any.
    pub hotkey: Mutex<Option<Shortcut>>,
    /// Set when registering the stored hotkey failed at startup; consumed once
    /// by `get_app_state` as the `hotkey_unavailable` notice.
    pub hotkey_error: Mutex<Option<String>>,
    /// When the window was last hidden because it lost focus (see `window::toggle_main`).
    pub last_blur_hide: Mutex<Option<Instant>>,
}

impl SharedState {
    pub fn new(config_dir: PathBuf, config: AppConfig) -> Self {
        SharedState {
            config_dir,
            config: Mutex::new(config),
            library: Mutex::new(None),
            dialog_open: AtomicBool::new(false),
            hotkey: Mutex::new(None),
            hotkey_error: Mutex::new(None),
            last_blur_hide: Mutex::new(None),
        }
    }
}
