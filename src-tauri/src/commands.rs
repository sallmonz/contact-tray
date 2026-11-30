//! Thin Tauri command layer over `contact-tray-core`. Errors are stable short
//! codes (`LibraryError::code()` or the config/dialog codes below).

use crate::state::SharedState;
use crate::{hotkey, settings_flow};
use contact_tray_core::config::{
    check_data_dir, copy_data, path_is_inside, save_config, AppConfig, CopyError, DirCheck,
    DirChoice,
};
use contact_tray_core::library::{Library, LibraryError, Notice};
use contact_tray_core::model::{AddOutcome, Contact, ContactInput};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Mutex, MutexGuard};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;

const SEARCH_LIMIT: usize = 50;
/// Event carrying a `Notice::code()` when the data file changed under us
/// (see `Library::take_notice`). Payload: the code string.
pub const DATA_NOTICE_EVENT: &str = "data-notice";
/// Name of the folder suggested under the user's Documents folder.
const SUGGESTED_FOLDER: &str = "Contact Tray";

/// DTO returned by `get_app_state` (not the managed state, see `SharedState`).
#[derive(Debug, Serialize)]
pub struct AppState {
    pub needs_setup: bool,
    pub settings: AppConfig,
    pub notice: Option<String>,
    /// Why a configured data folder cannot be used right now
    /// (`missing` | `corrupt` | `unsupported_version` | `io_error`);
    /// `None` on first run or when the folder is usable.
    pub setup_reason: Option<&'static str>,
    /// The configured folder that cannot be used (only with `setup_reason`).
    pub previous_dir: Option<PathBuf>,
    /// Suggested folder for new data (`Documents/Contact Tray`; not created).
    pub suggested_dir: Option<PathBuf>,
}

/// `setup_reason` for a configured folder that `check_data_dir` rejected.
fn setup_reason_for_check(check: DirCheck) -> &'static str {
    match check {
        DirCheck::Missing | DirCheck::NotADirectory => "missing",
        DirCheck::Corrupt => "corrupt",
        DirCheck::UnsupportedVersion => "unsupported_version",
        _ => "io_error",
    }
}

/// `setup_reason` for a folder that passed the check but failed to open.
fn setup_reason_for_open_error(e: &LibraryError) -> &'static str {
    match e.code() {
        "data_dir_missing" => "missing",
        "corrupt" => "corrupt",
        "unsupported_version" => "unsupported_version",
        _ => "io_error",
    }
}

/// True if `dir` is inside any of `bases` (see `path_is_inside`).
fn inside_any(dir: &Path, bases: &[PathBuf]) -> bool {
    bases.iter().any(|b| path_is_inside(dir, b))
}

/// Folders a data folder must never be inside: the install folder (an
/// update or uninstall replaces it; on macOS the whole `.app` bundle) and the
/// app's own config/data/cache folders (the uninstaller may delete them).
fn app_folders(app: &AppHandle) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            v.push(parent.to_path_buf());
        }
        v.extend(
            exe.ancestors()
                .filter(|a| a.extension().is_some_and(|e| e.eq_ignore_ascii_case("app")))
                .map(Path::to_path_buf),
        );
    }
    let p = app.path();
    v.extend(
        [
            p.app_config_dir(),
            p.app_data_dir(),
            p.app_local_data_dir(),
            p.app_cache_dir(),
            p.app_log_dir(),
            p.resource_dir(),
        ]
        .into_iter()
        .flatten(),
    );
    v
}

fn emit_notice(app: &AppHandle, notice: Option<Notice>) {
    if let Some(n) = notice {
        let _ = app.emit(DATA_NOTICE_EVENT, n.code());
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // A poisoned lock only means another command panicked; the data is still usable.
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn lib_err(e: LibraryError) -> String {
    e.code().to_string()
}

/// Run `f` against the open library, or fail with "data_dir_missing" if none.
/// A notice recorded meanwhile (file removed or damaged outside the app) is
/// sent to the UI as a `data-notice` event, whatever `f` returned.
fn with_library<T>(
    app: &AppHandle,
    state: &SharedState,
    f: impl FnOnce(&mut Library) -> Result<T, LibraryError>,
) -> Result<T, String> {
    let mut guard = lock(&state.library);
    let lib = guard.as_mut().ok_or("data_dir_missing")?;
    let result = f(lib);
    emit_notice(app, lib.take_notice());
    result.map_err(lib_err)
}

#[tauri::command]
pub fn get_app_state(app: AppHandle, state: State<'_, SharedState>) -> Result<AppState, String> {
    let settings = lock(&state.config).clone();
    let mut notice = None;
    let mut setup_reason = None;
    if let Some(dir) = settings.data_dir.clone() {
        // A folder without a data file yet is fine: it opens as a fresh book.
        let check = check_data_dir(&dir, DirChoice::UseExisting);
        if matches!(check, DirCheck::Ready | DirCheck::NoDataFile) {
            match Library::open(dir) {
                Ok((lib, n)) => {
                    *lock(&state.library) = Some(lib);
                    notice = n.map(|n| n.code().to_string());
                }
                Err(e) => setup_reason = Some(setup_reason_for_open_error(&e)),
            }
        } else {
            setup_reason = Some(setup_reason_for_check(check));
        }
    }
    let needs_setup = settings.data_dir.is_none() || setup_reason.is_some();
    if needs_setup {
        *lock(&state.library) = None;
    }
    // A failed startup hotkey registration is reported once, if nothing else is pending.
    if notice.is_none() {
        notice = lock(&state.hotkey_error).take();
    }
    Ok(AppState {
        needs_setup,
        previous_dir: setup_reason.and(settings.data_dir.clone()),
        settings,
        notice,
        setup_reason,
        suggested_dir: app
            .path()
            .document_dir()
            .ok()
            .map(|d| d.join(SUGGESTED_FOLDER)),
    })
}

#[tauri::command]
pub fn setup_data_dir(
    path: String,
    choice: DirChoice,
    use_existing_file: bool,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<DirCheck, String> {
    let dir = PathBuf::from(path);
    // Before check_data_dir, which may create the folder.
    if inside_any(&dir, &app_folders(&app)) {
        return Ok(DirCheck::InsideAppFolder);
    }
    let check = check_data_dir(&dir, choice);
    let accept =
        check == DirCheck::Ready || (check == DirCheck::ExistingFound && use_existing_file);
    if !accept {
        return Ok(check);
    }
    let (lib, notice) = Library::open(dir.clone()).map_err(lib_err)?;
    let mut cfg = lock(&state.config);
    let mut new_cfg = cfg.clone();
    new_cfg.data_dir = Some(dir);
    save_config(&state.config_dir, &new_cfg).map_err(|_| "config_save_failed".to_string())?;
    *cfg = new_cfg;
    *lock(&state.library) = Some(lib);
    emit_notice(&app, notice);
    Ok(check)
}

#[tauri::command]
pub fn search_contacts(
    query: String,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<Vec<Contact>, String> {
    with_library(&app, &state, |lib| {
        lib.refresh_if_changed()?;
        Ok(lib.search(&query, SEARCH_LIMIT))
    })
}

#[tauri::command]
pub fn add_contact(
    input: ContactInput,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<AddOutcome, String> {
    with_library(&app, &state, |lib| lib.add(input))
}

#[tauri::command]
pub fn update_contact(
    id: String,
    input: ContactInput,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<Contact, String> {
    with_library(&app, &state, |lib| lib.update(&id, input))
}

#[tauri::command]
pub fn delete_contact(
    id: String,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    with_library(&app, &state, |lib| lib.delete(&id))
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
pub fn change_data_dir(
    path: String,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    let to = PathBuf::from(path);
    if inside_any(&to, &app_folders(&app)) {
        return Err("inside_app_folder".to_string());
    }
    let mut cfg = lock(&state.config);
    let from = cfg.data_dir.clone().ok_or("data_dir_missing")?;
    copy_data(&from, &to).map_err(|e| match e {
        CopyError::TargetHasData => "target_has_data".to_string(),
        CopyError::Io(_) => "io_error".to_string(),
    })?;
    // The old folder is never deleted.
    let (lib, notice) = Library::open(to.clone()).map_err(lib_err)?;
    let mut new_cfg = cfg.clone();
    new_cfg.data_dir = Some(to);
    save_config(&state.config_dir, &new_cfg).map_err(|_| "config_save_failed".to_string())?;
    *cfg = new_cfg;
    *lock(&state.library) = Some(lib);
    emit_notice(&app, notice);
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

#[cfg(test)]
mod tests {
    use super::*;
    use contact_tray_core::model::BookError;
    use contact_tray_core::storage::StorageError;

    #[test]
    fn setup_reason_from_dir_check() {
        assert_eq!(setup_reason_for_check(DirCheck::Missing), "missing");
        assert_eq!(setup_reason_for_check(DirCheck::NotADirectory), "missing");
        assert_eq!(setup_reason_for_check(DirCheck::Corrupt), "corrupt");
        assert_eq!(
            setup_reason_for_check(DirCheck::UnsupportedVersion),
            "unsupported_version"
        );
        assert_eq!(setup_reason_for_check(DirCheck::Unreadable), "io_error");
        assert_eq!(setup_reason_for_check(DirCheck::NotWritable), "io_error");
    }

    #[test]
    fn setup_reason_from_open_error() {
        let cases: Vec<(LibraryError, &str)> = vec![
            (LibraryError::DataDirMissing, "missing"),
            (LibraryError::Corrupt, "corrupt"),
            (
                StorageError::UnsupportedVersion(9).into(),
                "unsupported_version",
            ),
            (
                StorageError::Io(std::io::Error::other("busy")).into(),
                "io_error",
            ),
            (BookError::Empty.into(), "io_error"),
        ];
        for (e, want) in cases {
            assert_eq!(setup_reason_for_open_error(&e), want, "{e}");
        }
    }

    #[test]
    fn inside_any_checks_every_base() {
        let d = tempfile::tempdir().unwrap();
        let install = d.path().join("Contact Tray");
        let appdata = d.path().join("AppData").join("io.example.app");
        std::fs::create_dir_all(&install).unwrap();
        let bases = vec![install.clone(), appdata.clone()];
        assert!(inside_any(&install.join("data"), &bases));
        assert!(inside_any(&appdata, &bases));
        assert!(!inside_any(&d.path().join("Contact Tray Data"), &bases));
        assert!(!inside_any(d.path(), &bases));
    }

    #[test]
    fn app_state_dto_field_names() {
        let s = AppState {
            needs_setup: true,
            settings: AppConfig::default(),
            notice: None,
            setup_reason: Some("missing"),
            previous_dir: Some(PathBuf::from("/data")),
            suggested_dir: Some(PathBuf::from("/docs/Contact Tray")),
        };
        let v = serde_json::to_value(&s).unwrap();
        for k in [
            "needs_setup",
            "settings",
            "notice",
            "setup_reason",
            "previous_dir",
            "suggested_dir",
        ] {
            assert!(v.get(k).is_some(), "{k}");
        }
        assert_eq!(v["setup_reason"], "missing");
    }
}
