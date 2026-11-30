use contact_tray_core::config::AppConfig;
use contact_tray_core::library::Library;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

/// Managed Tauri state shared by all commands.
pub struct SharedState {
    pub config_dir: PathBuf,
    pub config: Mutex<AppConfig>,
    pub library: Mutex<Option<Library>>,
    /// True while a native dialog is open, so the window is not auto-hidden on blur.
    pub dialog_open: AtomicBool,
}

impl SharedState {
    pub fn new(config_dir: PathBuf, config: AppConfig) -> Self {
        SharedState {
            config_dir,
            config: Mutex::new(config),
            library: Mutex::new(None),
            dialog_open: AtomicBool::new(false),
        }
    }
}
