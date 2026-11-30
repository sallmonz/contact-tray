//! Thin Tauri command layer over `contact-tray-core`. Errors are stable short
//! codes (`LibraryError::code()` or the config/dialog codes below).

use crate::state::SharedState;
use crate::{hotkey, settings_flow};
use contact_tray_core::config::{
    check_data_dir, copy_data, save_config, AppConfig, CopyError, DirCheck, DirChoice,
};
use contact_tray_core::library::{Library, LibraryError, Notice};
use contact_tray_core::model::{AddOutcome, Contact, ContactInput};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Mutex, MutexGuard};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;

const SEARCH_LIMIT: usize = 50;

/// DTO returned by `get_app_state` (not the managed state, see `SharedState`).
#[derive(Debug, Serialize)]
pub struct AppState {
    pub needs_setup: bool,
    pub settings: AppConfig,
    pub notice: Option<String>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // A poisoned lock only means another command panicked; the data is still usable.
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn lib_err(e: LibraryError) -> String {
    e.code().to_string()
}

fn notice_code(n: Notice) -> String {
    match n {
        Notice::RecoveredFromBackup => "recovered_from_backup".to_string(),
    }
}

/// Run `f` against the open library, or fail with "data_dir_missing" if none.
fn with_library<T>(
    state: &SharedState,
    f: impl FnOnce(&mut Library) -> Result<T, LibraryError>,
) -> Result<T, String> {
    let mut guard = lock(&state.library);
    let lib = guard.as_mut().ok_or("data_dir_missing")?;
    f(lib).map_err(lib_err)
}

#[tauri::command]
pub fn get_app_state(state: State<'_, SharedState>) -> Result<AppState, String> {
    let settings = lock(&state.config).clone();
    let mut notice = None;
    let mut needs_setup = true;
    if let Some(dir) = settings.data_dir.clone() {
        // A folder without a data file yet is fine: it opens as a fresh book.
        let usable = matches!(
            check_data_dir(&dir, DirChoice::UseExisting),
            DirCheck::Ready | DirCheck::NoDataFile
        );
        if usable {
            if let Ok((lib, n)) = Library::open(dir) {
                *lock(&state.library) = Some(lib);
                notice = n.map(notice_code);
                needs_setup = false;
            }
        }
    }
    if needs_setup {
        *lock(&state.library) = None;
    }
    // A failed startup hotkey registration is reported once, if nothing else is pending.
    if notice.is_none() {
        notice = lock(&state.hotkey_error).take();
    }
    Ok(AppState {
        needs_setup,
        settings,
        notice,
    })
}

#[tauri::command]
pub fn setup_data_dir(
    path: String,
    choice: DirChoice,
    use_existing_file: bool,
    state: State<'_, SharedState>,
) -> Result<DirCheck, String> {
    let dir = PathBuf::from(path);
    let check = check_data_dir(&dir, choice);
    let accept =
        check == DirCheck::Ready || (check == DirCheck::ExistingFound && use_existing_file);
    if !accept {
        return Ok(check);
    }
    let (lib, _notice) = Library::open(dir.clone()).map_err(lib_err)?;
    let mut cfg = lock(&state.config);
    let mut new_cfg = cfg.clone();
    new_cfg.data_dir = Some(dir);
    save_config(&state.config_dir, &new_cfg).map_err(|_| "config_save_failed".to_string())?;
    *cfg = new_cfg;
    *lock(&state.library) = Some(lib);
    Ok(check)
}

#[tauri::command]
pub fn search_contacts(
    query: String,
    state: State<'_, SharedState>,
) -> Result<Vec<Contact>, String> {
    with_library(&state, |lib| {
        lib.refresh_if_changed()?;
        Ok(lib.search(&query, SEARCH_LIMIT))
    })
}

#[tauri::command]
pub fn add_contact(
    input: ContactInput,
    state: State<'_, SharedState>,
) -> Result<AddOutcome, String> {
    with_library(&state, |lib| lib.add(input))
}

#[tauri::command]
pub fn update_contact(
    id: String,
    input: ContactInput,
    state: State<'_, SharedState>,
) -> Result<Contact, String> {
    with_library(&state, |lib| lib.update(&id, input))
}

#[tauri::command]
pub fn delete_contact(id: String, state: State<'_, SharedState>) -> Result<(), String> {
    with_library(&state, |lib| lib.delete(&id))
}

/// Real side effects for `settings_flow::apply`.
struct AppEffects<'a> {
    app: &'a AppHandle,
    config_dir: &'a std::path::Path,
    prev_hotkey: Option<tauri_plugin_global_shortcut::Shortcut>,
}

impl settings_flow::Effects for AppEffects<'_> {
    fn set_hotkey(&mut self, accelerator: &str) -> Result<(), String> {
        self.prev_hotkey = hotkey::current(self.app);
        hotkey::register(self.app, accelerator)
    }
    fn rollback_hotkey(&mut self) {
        hotkey::restore(self.app, self.prev_hotkey);
    }
    fn save_config(&mut self, cfg: &AppConfig) -> Result<(), String> {
        save_config(self.config_dir, cfg).map_err(|e| e.to_string())
    }
    fn set_autostart(&mut self, on: bool) -> Result<(), String> {
        let autolaunch = self.app.autolaunch();
        let r = if on {
            autolaunch.enable()
        } else {
            autolaunch.disable()
        };
        r.map_err(|e| e.to_string())
    }
}

/// Order (see `settings_flow::apply`): hotkey, then persist config, then OS
/// autostart; a later failure undoes the earlier steps. The data folder from
/// the UI is ignored (only `setup_data_dir` / `change_data_dir` change it).
#[tauri::command]
pub fn save_settings(
    settings: AppConfig,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    let mut cfg = lock(&state.config);
    let mut effects = AppEffects {
        app: &app,
        config_dir: &state.config_dir,
        prev_hotkey: None,
    };
    let outcome = settings_flow::apply(&mut effects, &cfg.clone(), settings);
    *cfg = outcome.config;
    match outcome.error {
        None => Ok(()),
        Some(code) => Err(code.to_string()),
    }
}

#[tauri::command]
pub fn change_data_dir(path: String, state: State<'_, SharedState>) -> Result<(), String> {
    let to = PathBuf::from(path);
    let mut cfg = lock(&state.config);
    let from = cfg.data_dir.clone().ok_or("data_dir_missing")?;
    copy_data(&from, &to).map_err(|e| match e {
        CopyError::TargetHasData => "target_has_data".to_string(),
        CopyError::Io(_) => "io_error".to_string(),
    })?;
    // The old folder is never deleted.
    let (lib, _notice) = Library::open(to.clone()).map_err(lib_err)?;
    let mut new_cfg = cfg.clone();
    new_cfg.data_dir = Some(to);
    save_config(&state.config_dir, &new_cfg).map_err(|_| "config_save_failed".to_string())?;
    *cfg = new_cfg;
    *lock(&state.library) = Some(lib);
    Ok(())
}

#[tauri::command]
pub fn hide_window(app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("main") {
        w.hide().map_err(|_| "window_error".to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn set_dialog_open(open: bool, state: State<'_, SharedState>) -> Result<(), String> {
    state.dialog_open.store(open, Ordering::SeqCst);
    Ok(())
}
