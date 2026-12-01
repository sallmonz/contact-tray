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

/// True when the open library already serves `configured`: it must then be
/// refreshed, never re-opened. Re-opening reads the folder again and replaces
/// memory, which loses contacts when the data file was removed or damaged
/// outside the app (memory is the newest copy then).
fn reuse_library(open_dir: Option<&Path>, configured: &Path) -> bool {
    open_dir.is_some_and(|d| same_folder(d, configured, cfg!(any(windows, target_os = "macos"))))
}

/// Compare two folder paths component by component (so trailing and doubled
/// separators do not matter), ignoring letter case when `case_insensitive`
/// (Windows and macOS, whose usual file systems are).
fn same_folder(a: &Path, b: &Path, case_insensitive: bool) -> bool {
    let (a, b): (Vec<_>, Vec<_>) = (a.components().collect(), b.components().collect());
    a.len() == b.len()
        && a.iter().zip(&b).all(|(x, y)| {
            let (x, y) = (
                x.as_os_str().to_string_lossy(),
                y.as_os_str().to_string_lossy(),
            );
            if case_insensitive {
                x.to_lowercase() == y.to_lowercase()
            } else {
                x == y
            }
        })
}

/// If `slot` holds the library for `dir`, refresh it in place and return the
/// refresh result and its notice. Memory stays whatever the result. `None`
/// when a library for `dir` must be opened instead.
fn refresh_same_folder(
    slot: &mut Option<Library>,
    dir: &Path,
) -> Option<(Result<(), LibraryError>, Option<Notice>)> {
    let lib = slot
        .as_mut()
        .filter(|l| reuse_library(Some(l.dir()), dir))?;
    let result = lib.refresh_if_changed();
    Some((result, lib.take_notice()))
}

/// Bring the library slot up to date for the configured folder `dir`, for
/// `get_app_state`. Returns the setup reason (folder unusable right now) and
/// a notice to show.
///
/// - Same folder already open: refresh only. On an error (folder unplugged,
///   damaged file) the library stays in memory, so "Try again" recovers it
///   by refreshing once the folder is back.
/// - No library, or one for another folder: check and open the folder; on
///   failure the slot is emptied (a library for another folder must not be
///   written to).
fn sync_library(slot: &mut Option<Library>, dir: &Path) -> (Option<&'static str>, Option<Notice>) {
    if let Some((result, notice)) = refresh_same_folder(slot, dir) {
        return (
            result.err().map(|e| setup_reason_for_open_error(&e)),
            notice,
        );
    }
    // A folder without a data file yet is fine: it opens as a fresh book.
    let check = check_data_dir(dir, DirChoice::UseExisting);
    let opened = if matches!(check, DirCheck::Ready | DirCheck::NoDataFile) {
        Library::open(dir.to_path_buf()).map_err(|e| setup_reason_for_open_error(&e))
    } else {
        Err(setup_reason_for_check(check))
    };
    match opened {
        Ok((lib, notice)) => {
            *slot = Some(lib);
            (None, notice)
        }
        Err(reason) => {
            *slot = None;
            (Some(reason), None)
        }
    }
}

fn copy_err(e: CopyError) -> String {
    match e {
        CopyError::TargetHasData => "target_has_data".to_string(),
        CopyError::Io(_) => "io_error".to_string(),
    }
}

/// The data part of `change_data_dir`: put the contacts into `to` and open
/// the library there. Returns the new library (or an error code) and the
/// notices to show. Never changes the config; on an error `slot` still holds
/// the library it held (refreshed), and nothing in `from` is deleted.
///
/// - The open library serves `from`: refresh it first (which writes a
///   missing or damaged data file back from memory); refuse on a refresh
///   error (`data_dir_missing`, `corrupt`, `unsupported_version`, ...), else
///   write memory into `to` (`Library::export_to`), not the files on disk,
///   which may be damaged or older.
/// - No library open for `from` (not expected from Settings): copy the files.
fn move_data(
    slot: &mut Option<Library>,
    from: &Path,
    to: &Path,
) -> (Result<Library, String>, Vec<Notice>) {
    let mut notices = Vec::new();
    let written = match refresh_same_folder(slot, from) {
        Some((result, notice)) => {
            notices.extend(notice);
            if let Err(e) = result {
                return (Err(lib_err(e)), notices);
            }
            match slot.as_ref() {
                Some(lib) => lib.export_to(to),
                None => return (Err("data_dir_missing".to_string()), notices),
            }
        }
        None => copy_data(from, to),
    };
    if let Err(e) = written {
        return (Err(copy_err(e)), notices);
    }
    // Reading the new folder back also checks what was written.
    match Library::open(to.to_path_buf()) {
        Ok((lib, notice)) => {
            notices.extend(notice);
            (Ok(lib), notices)
        }
        Err(e) => (Err(lib_err(e)), notices),
    }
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
    if let Some(dir) = settings.data_dir.as_deref() {
        let (reason, n) = sync_library(&mut lock(&state.library), dir);
        setup_reason = reason;
        notice = n.map(|n| n.code().to_string());
    }
    let needs_setup = settings.data_dir.is_none() || setup_reason.is_some();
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
    let mut cfg = lock(&state.config);
    let mut slot = lock(&state.library);
    // The folder that is already open (it was unplugged and is back, or was
    // re-created with "Create new"): refresh, which writes memory back,
    // instead of re-opening, which would replace memory with the disk state.
    let (opened, notice) = match refresh_same_folder(&mut slot, &dir) {
        Some((result, notice)) => {
            emit_notice(&app, notice);
            result.map_err(lib_err)?;
            (None, None)
        }
        None => {
            let (lib, notice) = Library::open(dir.clone()).map_err(lib_err)?;
            (Some(lib), notice)
        }
    };
    let mut new_cfg = cfg.clone();
    new_cfg.data_dir = Some(dir);
    save_config(&state.config_dir, &new_cfg).map_err(|_| "config_save_failed".to_string())?;
    *cfg = new_cfg;
    if let Some(lib) = opened {
        *slot = Some(lib);
    }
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
    let mut slot = lock(&state.library);
    // Writes the contacts from memory; the old folder is never deleted.
    let (moved, notices) = move_data(&mut slot, &from, &to);
    for n in notices {
        emit_notice(&app, Some(n));
    }
    let lib = moved?;
    let mut new_cfg = cfg.clone();
    new_cfg.data_dir = Some(to);
    save_config(&state.config_dir, &new_cfg).map_err(|_| "config_save_failed".to_string())?;
    *cfg = new_cfg;
    *slot = Some(lib);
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
    use contact_tray_core::storage::{StorageError, BACKUP_FILE, DATA_FILE};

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
    fn refused_change_while_the_repair_fails_maps_to_its_own_code() {
        assert_eq!(
            lib_err(LibraryError::DamagedFileNotRepaired),
            "data_file_repair_failed"
        );
        let d = tempfile::tempdir().unwrap();
        let (mut lib, _) = Library::open(d.path().to_path_buf()).unwrap();
        lib.add(contact("A", "a@x.test")).unwrap();
        std::fs::write(d.path().join(DATA_FILE), b"garbage").unwrap();
        std::fs::create_dir(d.path().join("contacts.json.tmp")).unwrap();
        let err = lib.add(contact("B", "b@x.test")).err().unwrap();
        assert_eq!(lib_err(err), "data_file_repair_failed");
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

    fn contact(name: &str, email: &str) -> ContactInput {
        ContactInput {
            name: name.into(),
            emails: vec![email.into()],
            ..Default::default()
        }
    }

    /// An open library for `dir` holding A and B (main has A+B, .bak has A).
    fn open_two(dir: &Path) -> Option<Library> {
        let (mut lib, _) = Library::open(dir.to_path_buf()).unwrap();
        lib.add(contact("A", "a@x.test")).unwrap();
        lib.add(contact("B", "b@x.test")).unwrap();
        Some(lib)
    }

    fn names_in(slot: &Option<Library>) -> Vec<String> {
        let mut n: Vec<String> = slot
            .as_ref()
            .expect("library must stay open")
            .search("", 100)
            .into_iter()
            .map(|c| c.name)
            .collect();
        n.sort();
        n
    }

    #[test]
    fn reuse_library_only_for_the_same_open_folder() {
        let a = Path::new("/data/a");
        assert!(reuse_library(Some(a), a));
        assert!(reuse_library(Some(a), Path::new("/data/a/")));
        assert!(reuse_library(Some(Path::new("/data//a/")), a));
        assert!(!reuse_library(Some(a), Path::new("/data/b")));
        assert!(!reuse_library(Some(a), Path::new("/data/a/b")));
        assert!(!reuse_library(None, a));
        assert_eq!(
            reuse_library(Some(a), Path::new("/Data/A")),
            cfg!(any(windows, target_os = "macos"))
        );
    }

    #[test]
    fn same_folder_case_rule() {
        let (a, b) = (
            Path::new("/Users/Me/Contact Tray"),
            Path::new("/users/me/contact tray/"),
        );
        assert!(same_folder(a, b, true));
        assert!(!same_folder(a, b, false));
        assert!(same_folder(Path::new("/ข้อมูล/"), Path::new("/ข้อมูล"), false));
        assert!(!same_folder(a, Path::new("/users/me"), true));
    }

    fn folder_names(dir: &Path) -> Vec<String> {
        let (lib, _) = Library::open(dir.to_path_buf()).unwrap();
        names_in(&Some(lib))
    }

    fn snapshot(dir: &Path) -> Vec<(String, Vec<u8>)> {
        let mut v: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| {
                let e = e.unwrap();
                (
                    e.file_name().to_string_lossy().into_owned(),
                    std::fs::read(e.path()).unwrap(),
                )
            })
            .collect();
        v.sort();
        v
    }

    #[test]
    fn move_with_a_damaged_file_writes_every_contact_from_memory() {
        let d = tempfile::tempdir().unwrap();
        let from = d.path().join("old");
        std::fs::create_dir(&from).unwrap();
        let mut slot = open_two(&from);
        std::fs::write(from.join(DATA_FILE), b"{ broken").unwrap();
        let to = d.path().join("new");
        let (moved, notices) = move_data(&mut slot, &from, &to);
        let lib = moved.unwrap();
        assert_eq!(notices, vec![Notice::DataFileDamagedRestored]);
        assert_eq!(lib.dir(), to.as_path());
        assert_eq!(names_in(&Some(lib)), vec!["A", "B"]);
        assert_eq!(folder_names(&to), vec!["A", "B"]);
        // The old folder keeps its files (repaired from memory, damaged copy kept).
        assert_eq!(folder_names(&from), vec!["A", "B"]);
    }

    #[test]
    fn move_with_a_missing_file_writes_every_contact() {
        let d = tempfile::tempdir().unwrap();
        let from = d.path().join("old");
        std::fs::create_dir(&from).unwrap();
        let mut slot = open_two(&from);
        std::fs::remove_file(from.join(DATA_FILE)).unwrap();
        std::fs::remove_file(from.join(BACKUP_FILE)).unwrap();
        let to = d.path().join("new");
        let (moved, _) = move_data(&mut slot, &from, &to);
        assert_eq!(names_in(&Some(moved.unwrap())), vec!["A", "B"]);
        assert_eq!(folder_names(&to), vec!["A", "B"]);
    }

    #[test]
    fn move_refusals_keep_the_library_and_touch_nothing() {
        let d = tempfile::tempdir().unwrap();
        let from = d.path().join("old");
        std::fs::create_dir(&from).unwrap();
        let mut slot = open_two(&from);

        // A newer-schema data file in the old folder: refuse, keep it as is.
        let newer = br#"{"schema_version": 99, "contacts": []}"#;
        std::fs::write(from.join(DATA_FILE), newer).unwrap();
        let before = snapshot(&from);
        let to = d.path().join("new");
        let (moved, _) = move_data(&mut slot, &from, &to);
        assert_eq!(moved.err().as_deref(), Some("unsupported_version"));
        assert!(!to.exists(), "target not created");
        assert_eq!(snapshot(&from), before);
        assert_eq!(slot.as_ref().map(Library::dir), Some(from.as_path()));
        assert_eq!(names_in(&slot), vec!["A", "B"]);

        // A target that already has data.
        std::fs::write(from.join(DATA_FILE), b"{ broken").unwrap();
        let busy = d.path().join("busy");
        std::fs::create_dir(&busy).unwrap();
        std::fs::write(busy.join(BACKUP_FILE), b"precious").unwrap();
        let (moved, _) = move_data(&mut slot, &from, &busy);
        assert_eq!(moved.err().as_deref(), Some("target_has_data"));
        assert_eq!(
            snapshot(&busy),
            vec![(BACKUP_FILE.to_string(), b"precious".to_vec())]
        );
        assert_eq!(slot.as_ref().map(Library::dir), Some(from.as_path()));
        assert_eq!(names_in(&slot), vec!["A", "B"]);

        // The old folder is gone (drive unplugged).
        std::fs::remove_dir_all(&from).unwrap();
        let (moved, _) = move_data(&mut slot, &from, &to);
        assert_eq!(moved.err().as_deref(), Some("data_dir_missing"));
        assert!(!to.exists());
        assert_eq!(names_in(&slot), vec!["A", "B"]);
    }

    #[test]
    fn move_with_a_damaged_file_no_backup_and_a_failed_repair_keeps_every_contact() {
        // T5: no .bak, the repair cannot run (saves blocked in the old folder).
        let d = tempfile::tempdir().unwrap();
        let from = d.path().join("old");
        std::fs::create_dir(&from).unwrap();
        let (mut lib, _) = Library::open(from.clone()).unwrap();
        lib.add(contact("A", "a@x.test")).unwrap();
        assert!(!from.join(BACKUP_FILE).exists());
        let mut slot = Some(lib);
        std::fs::write(from.join(DATA_FILE), b"garbage").unwrap();
        std::fs::create_dir(from.join("contacts.json.tmp")).unwrap();
        let to = d.path().join("new");
        let (moved, notices) = move_data(&mut slot, &from, &to);
        assert_eq!(notices, vec![Notice::DataFileDamaged]);
        assert_eq!(names_in(&Some(moved.unwrap())), vec!["A"]);
        assert_eq!(folder_names(&to), vec!["A"]);
        assert_eq!(std::fs::read(from.join(DATA_FILE)).unwrap(), b"garbage");
    }

    #[test]
    fn move_without_an_open_library_copies_the_files() {
        let d = tempfile::tempdir().unwrap();
        let from = d.path().join("old");
        std::fs::create_dir(&from).unwrap();
        drop(open_two(&from));
        let mut slot = None;
        let to = d.path().join("new");
        let (moved, notices) = move_data(&mut slot, &from, &to);
        assert!(notices.is_empty());
        assert_eq!(names_in(&Some(moved.unwrap())), vec!["A", "B"]);
        assert!(slot.is_none());
    }

    #[test]
    fn app_state_with_both_files_gone_keeps_memory_instead_of_opening_empty() {
        let d = tempfile::tempdir().unwrap();
        let mut slot = open_two(d.path());
        std::fs::remove_file(d.path().join(DATA_FILE)).unwrap();
        std::fs::remove_file(d.path().join(BACKUP_FILE)).unwrap();
        let (reason, notice) = sync_library(&mut slot, d.path());
        assert_eq!(reason, None);
        assert_eq!(notice, Some(Notice::DataFileRestored));
        assert_eq!(names_in(&slot), vec!["A", "B"]);
        // The next add keeps everybody.
        slot.as_mut()
            .unwrap()
            .add(contact("C", "c@x.test"))
            .unwrap();
        let (reopened, _) = Library::open(d.path().to_path_buf()).unwrap();
        assert_eq!(names_in(&Some(reopened)), vec!["A", "B", "C"]);
    }

    #[test]
    fn app_state_with_damaged_main_keeps_memory_not_backup() {
        let d = tempfile::tempdir().unwrap();
        let mut slot = open_two(d.path());
        std::fs::write(d.path().join(DATA_FILE), b"{ broken").unwrap();
        let (reason, notice) = sync_library(&mut slot, d.path());
        assert_eq!(reason, None);
        assert_eq!(notice, Some(Notice::DataFileDamagedRestored));
        assert_eq!(names_in(&slot), vec!["A", "B"]);
        // Memory was written back as the data file (not the older backup).
        let (reopened, n) = Library::open(d.path().to_path_buf()).unwrap();
        assert_eq!(n, None);
        assert_eq!(names_in(&Some(reopened)), vec!["A", "B"]);
    }

    #[test]
    fn app_state_with_folder_gone_needs_setup_but_keeps_the_library_and_try_again_recovers() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("usb");
        std::fs::create_dir(&dir).unwrap();
        let mut slot = open_two(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        let (reason, notice) = sync_library(&mut slot, &dir);
        assert_eq!(reason, Some("missing"));
        assert_eq!(notice, None);
        assert_eq!(names_in(&slot), vec!["A", "B"]);
        // "Try again" once the drive is back.
        std::fs::create_dir(&dir).unwrap();
        let (reason, notice) = sync_library(&mut slot, &dir);
        assert_eq!(reason, None);
        assert_eq!(notice, Some(Notice::DataFileRestored));
        assert_eq!(names_in(&slot), vec!["A", "B"]);
        assert!(dir.join(DATA_FILE).exists());
    }

    #[test]
    fn app_state_opens_when_no_library_or_a_different_folder_is_open() {
        let d = tempfile::tempdir().unwrap();
        let (one, two) = (d.path().join("one"), d.path().join("two"));
        std::fs::create_dir(&one).unwrap();
        std::fs::create_dir(&two).unwrap();
        drop(open_two(&two));
        let mut slot = None;
        assert_eq!(sync_library(&mut slot, &one), (None, None));
        assert_eq!(slot.as_ref().map(Library::dir), Some(one.as_path()));
        assert_eq!(sync_library(&mut slot, &two), (None, None));
        assert_eq!(names_in(&slot), vec!["A", "B"]);
        // A different, unusable folder: the other folder's library is not kept.
        let gone = d.path().join("gone");
        assert_eq!(sync_library(&mut slot, &gone), (Some("missing"), None));
        assert!(slot.is_none());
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
