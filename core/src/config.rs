//! Per-machine app config (kept outside the data folder) and data-folder
//! validation / copying for the first-run flow.

use crate::storage::{self, StorageError, BACKUP_FILE, DATA_FILE};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

pub const CONFIG_FILE: &str = "config.json";
const CONFIG_TMP_FILE: &str = "config.json.tmp";
const PROBE_FILE: &str = ".contact-tray-write-probe";
const COPY_TMP_FILE: &str = "contacts.json.tmp";
const BACKUP_TMP_FILE: &str = "contacts.json.bak.tmp";
const DEFAULT_HOTKEY: &str = "CmdOrCtrl+Shift+Space";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub data_dir: Option<PathBuf>,
    pub hotkey: String,
    pub clipboard_prefill: bool,
    pub autostart: bool,
    pub language: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            data_dir: None,
            hotkey: DEFAULT_HOTKEY.to_string(),
            clipboard_prefill: true,
            autostart: false,
            language: None,
        }
    }
}

/// Load the config; a missing, empty or invalid file yields the defaults.
pub fn load_config(config_dir: &Path) -> AppConfig {
    fs::read(config_dir.join(CONFIG_FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn write_synced(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut f = File::create(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}

/// Atomically write the config (temp file + rename), creating `config_dir`.
pub fn save_config(config_dir: &Path, cfg: &AppConfig) -> std::io::Result<()> {
    fs::create_dir_all(config_dir)?;
    let json = serde_json::to_vec_pretty(cfg).map_err(std::io::Error::other)?;
    let tmp = config_dir.join(CONFIG_TMP_FILE);
    let result =
        write_synced(&tmp, &json).and_then(|()| fs::rename(&tmp, config_dir.join(CONFIG_FILE)));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DirChoice {
    CreateNew,
    UseExisting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DirCheck {
    Ready,
    Missing,
    NotADirectory,
    NotWritable,
    NoDataFile,
    Corrupt,
    ExistingFound,
}

/// Create and delete a small probe file to see whether the directory is writable.
fn is_writable(dir: &Path) -> bool {
    let probe = dir.join(PROBE_FILE);
    let ok = File::create(&probe).is_ok();
    let _ = fs::remove_file(&probe);
    ok
}

/// Validate a user-chosen data folder. `CreateNew` never touches an existing
/// data file (it reports `ExistingFound` so the UI can ask).
pub fn check_data_dir(dir: &Path, choice: DirChoice) -> DirCheck {
    if !dir.exists() {
        return match choice {
            DirChoice::UseExisting => DirCheck::Missing,
            DirChoice::CreateNew => {
                if fs::create_dir_all(dir).is_ok() && is_writable(dir) {
                    DirCheck::Ready
                } else {
                    DirCheck::NotWritable
                }
            }
        };
    }
    if !dir.is_dir() {
        return DirCheck::NotADirectory;
    }
    if !is_writable(dir) {
        return DirCheck::NotWritable;
    }
    match choice {
        DirChoice::CreateNew => {
            if dir.join(DATA_FILE).exists() || dir.join(BACKUP_FILE).exists() {
                DirCheck::ExistingFound
            } else {
                DirCheck::Ready
            }
        }
        DirChoice::UseExisting => match storage::load(dir) {
            Ok(storage::LoadOutcome::Fresh(_)) => DirCheck::NoDataFile,
            // A backup recovery is usable: the next save makes it permanent.
            Ok(_) => DirCheck::Ready,
            // The UI cannot use a newer-format or unreadable file either,
            // so these are reported as Corrupt too.
            Err(
                StorageError::Corrupt | StorageError::UnsupportedVersion(_) | StorageError::Io(_),
            ) => DirCheck::Corrupt,
        },
    }
}

#[derive(Debug)]
pub enum CopyError {
    TargetHasData,
    Io(std::io::Error),
}

impl fmt::Display for CopyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CopyError::TargetHasData => write!(f, "target folder already contains a data file"),
            CopyError::Io(e) => write!(f, "copy I/O error: {e}"),
        }
    }
}

impl std::error::Error for CopyError {}

impl From<std::io::Error> for CopyError {
    fn from(e: std::io::Error) -> Self {
        CopyError::Io(e)
    }
}

/// Copy `src` to `dest` through `tmp` (synced, then renamed into place).
fn copy_atomic(src: &Path, dest: &Path, tmp: &Path) -> std::io::Result<()> {
    let result = (|| {
        let bytes = fs::read(src)?;
        write_synced(tmp, &bytes)?;
        fs::rename(tmp, dest)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

/// Copy `contacts.json` (and `contacts.json.bak` if present) from `from` to
/// `to`. Creates `to`, refuses if it already has a data file or backup, never
/// deletes anything in `from`. The backup is copied first so a failure never
/// leaves a main file behind that would block a retry; on failure the files
/// this call created are removed.
pub fn copy_data(from: &Path, to: &Path) -> Result<(), CopyError> {
    let src = from.join(DATA_FILE);
    if !src.is_file() {
        return Err(CopyError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "source folder has no data file",
        )));
    }
    fs::create_dir_all(to)?;
    let dest = to.join(DATA_FILE);
    let dest_bak = to.join(BACKUP_FILE);
    if dest.exists() || dest_bak.exists() {
        return Err(CopyError::TargetHasData);
    }
    let src_bak = from.join(BACKUP_FILE);
    let copy_bak = src_bak.exists();
    if copy_bak {
        copy_atomic(&src_bak, &dest_bak, &to.join(BACKUP_TMP_FILE))?;
    }
    if let Err(e) = copy_atomic(&src, &dest, &to.join(COPY_TMP_FILE)) {
        if copy_bak {
            let _ = fs::remove_file(&dest_bak);
        }
        return Err(e.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn config_defaults_match_spec() {
        let c = AppConfig::default();
        assert_eq!(c.data_dir, None);
        assert_eq!(c.hotkey, "CmdOrCtrl+Shift+Space");
        assert!(c.clipboard_prefill);
        assert!(!c.autostart);
        assert_eq!(c.language, None);
    }

    #[test]
    fn missing_or_invalid_config_yields_defaults() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(load_config(d.path()), AppConfig::default());
        assert_eq!(load_config(&d.path().join("nope")), AppConfig::default());
        for junk in ["", "not json", "[1,2]", "{\"hotkey\": 5}"] {
            fs::write(d.path().join(CONFIG_FILE), junk).unwrap();
            assert_eq!(load_config(d.path()), AppConfig::default(), "{junk:?}");
        }
        // Partial file keeps defaults for missing fields.
        fs::write(d.path().join(CONFIG_FILE), "{\"autostart\": true}").unwrap();
        let c = load_config(d.path());
        assert!(c.autostart);
        assert_eq!(c.hotkey, "CmdOrCtrl+Shift+Space");
    }

    #[test]
    fn config_roundtrip() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("cfg");
        let c = AppConfig {
            data_dir: Some(PathBuf::from("/tmp/somewhere")),
            hotkey: "Alt+K".into(),
            clipboard_prefill: false,
            autostart: true,
            language: Some("th".into()),
        };
        save_config(&dir, &c).unwrap();
        assert_eq!(load_config(&dir), c);
        assert!(!dir.join("config.json.tmp").exists());
    }

    #[test]
    fn dir_enums_serialize_snake_case() {
        assert_eq!(
            serde_json::to_string(&DirCheck::NotADirectory).unwrap(),
            "\"not_a_directory\""
        );
        assert_eq!(
            serde_json::to_string(&DirCheck::ExistingFound).unwrap(),
            "\"existing_found\""
        );
        assert_eq!(
            serde_json::to_string(&DirChoice::UseExisting).unwrap(),
            "\"use_existing\""
        );
    }

    #[test]
    fn create_new_empty_dir_is_ready_and_leaves_no_probe() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(
            check_data_dir(d.path(), DirChoice::CreateNew),
            DirCheck::Ready
        );
        assert_eq!(fs::read_dir(d.path()).unwrap().count(), 0);
    }

    #[test]
    fn create_new_missing_dir_is_created() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a/b");
        assert_eq!(check_data_dir(&p, DirChoice::CreateNew), DirCheck::Ready);
        assert!(p.is_dir());
    }

    #[test]
    fn create_new_with_existing_data_reports_existing_found() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join(DATA_FILE), "keep me").unwrap();
        assert_eq!(
            check_data_dir(d.path(), DirChoice::CreateNew),
            DirCheck::ExistingFound
        );
        assert_eq!(
            fs::read_to_string(d.path().join(DATA_FILE)).unwrap(),
            "keep me"
        );
    }

    #[test]
    fn use_existing_without_file_is_no_data_file() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(
            check_data_dir(d.path(), DirChoice::UseExisting),
            DirCheck::NoDataFile
        );
    }

    #[test]
    fn use_existing_valid_file_is_ready() {
        let d = tempfile::tempdir().unwrap();
        crate::storage::save(d.path(), &crate::model::Book::default()).unwrap();
        assert_eq!(
            check_data_dir(d.path(), DirChoice::UseExisting),
            DirCheck::Ready
        );
    }

    #[test]
    fn use_existing_corrupt_file_is_corrupt() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join(DATA_FILE), "{ broken").unwrap();
        assert_eq!(
            check_data_dir(d.path(), DirChoice::UseExisting),
            DirCheck::Corrupt
        );
    }

    #[test]
    fn file_path_is_not_a_directory() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("file.txt");
        fs::write(&f, "x").unwrap();
        assert_eq!(
            check_data_dir(&f, DirChoice::CreateNew),
            DirCheck::NotADirectory
        );
        assert_eq!(
            check_data_dir(&f, DirChoice::UseExisting),
            DirCheck::NotADirectory
        );
    }

    #[test]
    fn use_existing_missing_path_is_missing() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("ghost");
        assert_eq!(
            check_data_dir(&p, DirChoice::UseExisting),
            DirCheck::Missing
        );
        assert!(!p.exists());
    }

    #[cfg(unix)]
    #[test]
    fn read_only_dir_is_not_writable() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("ro");
        fs::create_dir(&p).unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o555)).unwrap();
        let probe_ok = fs::write(p.join("probe"), "x").is_ok();
        if probe_ok {
            let _ = fs::remove_file(p.join("probe"));
            fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
            eprintln!("skipping read_only_dir_is_not_writable: permissions not enforced (root?)");
            return;
        }
        let r = check_data_dir(&p, DirChoice::CreateNew);
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(r, DirCheck::NotWritable);
    }

    fn seed(dir: &Path) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join(DATA_FILE), "main").unwrap();
        fs::write(dir.join(BACKUP_FILE), "bak").unwrap();
    }

    #[test]
    fn copy_data_keeps_source_and_refuses_overwrite() {
        let d = tempfile::tempdir().unwrap();
        let (from, to) = (d.path().join("from"), d.path().join("to"));
        seed(&from);
        copy_data(&from, &to).unwrap();
        assert_eq!(fs::read_to_string(to.join(DATA_FILE)).unwrap(), "main");
        assert_eq!(fs::read_to_string(to.join(BACKUP_FILE)).unwrap(), "bak");
        assert_eq!(fs::read_to_string(from.join(DATA_FILE)).unwrap(), "main");
        assert!(from.join(BACKUP_FILE).exists());
        assert!(!to.join("contacts.json.tmp").exists());

        fs::write(from.join(DATA_FILE), "changed").unwrap();
        assert!(matches!(
            copy_data(&from, &to),
            Err(CopyError::TargetHasData)
        ));
        assert_eq!(fs::read_to_string(to.join(DATA_FILE)).unwrap(), "main");
    }

    #[test]
    fn copy_data_without_backup_and_missing_source() {
        let d = tempfile::tempdir().unwrap();
        let (from, to) = (d.path().join("from"), d.path().join("to"));
        fs::create_dir_all(&from).unwrap();
        fs::write(from.join(DATA_FILE), "main").unwrap();
        copy_data(&from, &to).unwrap();
        assert!(!to.join(BACKUP_FILE).exists());
        let r = copy_data(&d.path().join("ghost"), &d.path().join("to2"));
        assert!(matches!(r, Err(CopyError::Io(_))));
    }

    #[test]
    fn copy_data_refuses_when_target_has_only_bak() {
        let d = tempfile::tempdir().unwrap();
        let (from, to) = (d.path().join("from"), d.path().join("to"));
        seed(&from);
        fs::create_dir_all(&to).unwrap();
        fs::write(to.join(BACKUP_FILE), "precious").unwrap();
        assert!(matches!(
            copy_data(&from, &to),
            Err(CopyError::TargetHasData)
        ));
        assert_eq!(
            fs::read_to_string(to.join(BACKUP_FILE)).unwrap(),
            "precious"
        );
        assert!(!to.join(DATA_FILE).exists());
    }

    #[test]
    fn copy_data_failure_leaves_no_partial_state_and_retry_works() {
        let d = tempfile::tempdir().unwrap();
        let (from, to) = (d.path().join("from"), d.path().join("to"));
        fs::create_dir_all(&from).unwrap();
        fs::write(from.join(DATA_FILE), "main").unwrap();
        // A directory named like the backup makes copying it fail.
        fs::create_dir(from.join(BACKUP_FILE)).unwrap();
        assert!(matches!(copy_data(&from, &to), Err(CopyError::Io(_))));
        let left: Vec<_> = fs::read_dir(&to)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert!(left.is_empty(), "left behind: {left:?}");
        fs::remove_dir(from.join(BACKUP_FILE)).unwrap();
        copy_data(&from, &to).unwrap();
        assert_eq!(fs::read_to_string(to.join(DATA_FILE)).unwrap(), "main");
    }
}
