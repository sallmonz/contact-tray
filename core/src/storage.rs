use crate::model::{Book, SCHEMA_VERSION};
use std::fmt;
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const DATA_FILE: &str = "contacts.json";
pub const BACKUP_FILE: &str = "contacts.json.bak";

#[derive(Debug)]
pub enum LoadOutcome {
    Fresh(Book),
    Loaded(Book),
    RecoveredFromBackup(Book),
}

#[derive(Debug)]
pub enum StorageError {
    Io(std::io::Error),
    Corrupt,
    UnsupportedVersion(u32),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StorageError::Io(e) => write!(f, "storage I/O error: {e}"),
            StorageError::Corrupt => write!(f, "contacts file is corrupt"),
            StorageError::UnsupportedVersion(v) => {
                write!(f, "contacts file has unsupported schema version {v}")
            }
        }
    }
}

impl std::error::Error for StorageError {}

impl From<std::io::Error> for StorageError {
    fn from(e: std::io::Error) -> Self {
        StorageError::Io(e)
    }
}

const TMP_FILE: &str = "contacts.json.tmp";
const BACKUP_TMP_FILE: &str = "contacts.json.bak.tmp";

/// Parse file bytes into a `Book`. Empty or malformed content is `Corrupt`;
/// a newer `schema_version` is rejected before the full shape is checked.
fn parse(bytes: &[u8]) -> Result<Book, StorageError> {
    if bytes.is_empty() {
        return Err(StorageError::Corrupt);
    }
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| StorageError::Corrupt)?;
    let version = value
        .get("schema_version")
        .and_then(serde_json::Value::as_u64)
        .ok_or(StorageError::Corrupt)?;
    if version > u64::from(SCHEMA_VERSION) {
        return Err(StorageError::UnsupportedVersion(
            u32::try_from(version).unwrap_or(u32::MAX),
        ));
    }
    serde_json::from_value(value).map_err(|_| StorageError::Corrupt)
}

/// Read and parse one file. `Ok(None)` when it does not exist.
fn read_book(path: &Path) -> Result<Option<Book>, StorageError> {
    match fs::read(path) {
        Ok(bytes) => parse(&bytes).map(Some),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(StorageError::Io(e)),
    }
}

/// Load the book. Never modifies any file; recovery from the backup only
/// becomes permanent when the caller saves.
pub fn load(dir: &Path) -> Result<LoadOutcome, StorageError> {
    match read_book(&dir.join(DATA_FILE)) {
        Ok(Some(book)) => Ok(LoadOutcome::Loaded(book)),
        Ok(None) => match read_book(&dir.join(BACKUP_FILE))? {
            Some(book) => Ok(LoadOutcome::RecoveredFromBackup(book)),
            None => Ok(LoadOutcome::Fresh(Book::default())),
        },
        Err(StorageError::Corrupt) => match read_book(&dir.join(BACKUP_FILE))? {
            Some(book) => Ok(LoadOutcome::RecoveredFromBackup(book)),
            None => Err(StorageError::Corrupt),
        },
        Err(e) => Err(e),
    }
}

fn write_synced(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut f = File::create(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}

/// Atomically write the book: temp file, then (if the current main file is
/// valid) refresh the backup, then rename over the main file. A corrupt
/// existing main file is never copied over the backup.
pub fn save(dir: &Path, book: &Book) -> Result<(), StorageError> {
    let json = serde_json::to_vec_pretty(book).map_err(|_| StorageError::Corrupt)?;
    let main = dir.join(DATA_FILE);
    let tmp = dir.join(TMP_FILE);
    // Read the current main file first: refuse to overwrite a newer-format
    // file before touching anything on disk.
    let current = fs::read(&main).ok();
    if let Some(Err(StorageError::UnsupportedVersion(v))) = current.as_deref().map(parse) {
        return Err(StorageError::UnsupportedVersion(v));
    }
    let result = (|| -> Result<(), StorageError> {
        write_synced(&tmp, &json)?;
        if let Some(current) = current {
            if parse(&current).is_ok() {
                let bak_tmp = dir.join(BACKUP_TMP_FILE);
                let copied = write_synced(&bak_tmp, &current)
                    .and_then(|()| fs::rename(&bak_tmp, dir.join(BACKUP_FILE)));
                if let Err(e) = copied {
                    let _ = fs::remove_file(&bak_tmp);
                    return Err(e.into());
                }
            }
        }
        fs::rename(&tmp, &main)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// True only when the main file exists, can be read, and is damaged (empty
/// or not a valid book). A newer-schema file is NOT damaged: it is a
/// legitimate file from a newer app version and must never be moved.
pub fn main_is_damaged(dir: &Path) -> bool {
    match fs::read(dir.join(DATA_FILE)) {
        Ok(bytes) => matches!(parse(&bytes), Err(StorageError::Corrupt)),
        Err(_) => false,
    }
}

/// True when `contacts.json.bak` exists and holds a valid book.
pub fn backup_is_usable(dir: &Path) -> bool {
    matches!(read_book(&dir.join(BACKUP_FILE)), Ok(Some(_)))
}

/// Upper bound on the numeric suffix tried for a damaged copy's name.
const MAX_DAMAGED_SUFFIX: u32 = 1000;

fn damaged_name(stamp: &str, n: u32) -> String {
    if n == 1 {
        format!("contacts.damaged-{stamp}.json")
    } else {
        format!("contacts.damaged-{stamp}-{n}.json")
    }
}

/// Move the main file aside as `contacts.damaged-<stamp>.json` (or
/// `…-<n>.json` if that name is taken) in the same folder and return the new
/// path. Never replaces an existing file: a name is used only when nothing
/// (file, folder or link) exists under it.
pub fn set_aside_damaged(dir: &Path, stamp: &str) -> std::io::Result<PathBuf> {
    let main = dir.join(DATA_FILE);
    for n in 1..=MAX_DAMAGED_SUFFIX {
        let target = dir.join(damaged_name(stamp, n));
        match fs::symlink_metadata(&target) {
            Err(e) if e.kind() == ErrorKind::NotFound => {
                fs::rename(&main, &target)?;
                return Ok(target);
            }
            _ => continue,
        }
    }
    Err(std::io::Error::new(
        ErrorKind::AlreadyExists,
        "no free name for the damaged copy",
    ))
}

/// Undo `set_aside_damaged`: move `aside` back to the main file name, but
/// only while no main file exists (never replaces one).
pub fn put_back_damaged(dir: &Path, aside: &Path) -> std::io::Result<()> {
    let main = dir.join(DATA_FILE);
    match fs::symlink_metadata(&main) {
        Err(e) if e.kind() == ErrorKind::NotFound => fs::rename(aside, &main),
        _ => Err(std::io::Error::new(
            ErrorKind::AlreadyExists,
            "a data file appeared meanwhile",
        )),
    }
}

pub fn modified_time(dir: &Path) -> Option<SystemTime> {
    fs::metadata(dir.join(DATA_FILE)).ok()?.modified().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Contact;
    use std::fs;

    fn book_with(name: &str, notes: &str) -> Book {
        let mut b = Book::default();
        b.contacts.push(Contact {
            id: "id-1".into(),
            name: name.into(),
            notes: notes.into(),
            emails: vec!["somchai@example.test".into()],
            ..Contact::default()
        });
        b
    }

    fn names(o: LoadOutcome) -> String {
        match o {
            LoadOutcome::Fresh(b)
            | LoadOutcome::Loaded(b)
            | LoadOutcome::RecoveredFromBackup(b) => b
                .contacts
                .first()
                .map(|c| c.name.clone())
                .unwrap_or_default(),
        }
    }

    #[test]
    fn roundtrip_keeps_thai_text() {
        let dir = tempfile::tempdir().unwrap();
        let book = book_with("สมชาย ใจดี", "บรรทัดหนึ่ง\nบรรทัดสอง\r\nสาม");
        save(dir.path(), &book).unwrap();
        match load(dir.path()).unwrap() {
            LoadOutcome::Loaded(b) => assert_eq!(b, book),
            other => panic!("unexpected {other:?}"),
        }
        let text = fs::read_to_string(dir.path().join(DATA_FILE)).unwrap();
        let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        assert!(compact.starts_with("{\"schema_version\""));
        assert!(modified_time(dir.path()).is_some());
    }

    #[test]
    fn load_without_file_is_fresh() {
        let dir = tempfile::tempdir().unwrap();
        assert!(
            matches!(load(dir.path()).unwrap(), LoadOutcome::Fresh(b) if b.contacts.is_empty())
        );
        assert!(modified_time(dir.path()).is_none());
    }

    #[test]
    fn second_save_keeps_previous_version_as_backup() {
        let dir = tempfile::tempdir().unwrap();
        save(dir.path(), &book_with("คนแรก", "")).unwrap();
        save(dir.path(), &book_with("คนที่สอง", "")).unwrap();
        let bak = fs::read_to_string(dir.path().join(BACKUP_FILE)).unwrap();
        assert!(bak.contains("คนแรก"));
        let main = fs::read_to_string(dir.path().join(DATA_FILE)).unwrap();
        assert!(main.contains("คนที่สอง"));
        for e in fs::read_dir(dir.path()).unwrap() {
            let n = e.unwrap().file_name().to_string_lossy().into_owned();
            assert!(!n.ends_with(".tmp"), "leftover {n}");
        }
    }

    #[test]
    fn corrupt_main_recovers_from_backup() {
        let dir = tempfile::tempdir().unwrap();
        save(dir.path(), &book_with("เก่า", "")).unwrap();
        save(dir.path(), &book_with("ใหม่", "")).unwrap();
        let main = dir.path().join(DATA_FILE);
        fs::write(&main, b"{ not json").unwrap();
        let out = load(dir.path()).unwrap();
        assert!(matches!(out, LoadOutcome::RecoveredFromBackup(_)));
        assert_eq!(names(out), "เก่า");
        assert_eq!(fs::read(&main).unwrap(), b"{ not json");
    }

    #[test]
    fn empty_file_is_treated_as_corrupt() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(DATA_FILE), b"").unwrap();
        assert!(matches!(load(dir.path()), Err(StorageError::Corrupt)));
    }

    #[test]
    fn both_corrupt_leaves_files_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let (m, b) = (dir.path().join(DATA_FILE), dir.path().join(BACKUP_FILE));
        fs::write(&m, b"garbage-main").unwrap();
        fs::write(&b, b"").unwrap();
        assert!(matches!(load(dir.path()), Err(StorageError::Corrupt)));
        assert_eq!(fs::read(&m).unwrap(), b"garbage-main");
        assert_eq!(fs::read(&b).unwrap(), b"");
    }

    #[test]
    fn newer_schema_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(DATA_FILE),
            br#"{"schema_version": 99, "contacts": [], "future": true}"#,
        )
        .unwrap();
        assert!(matches!(
            load(dir.path()),
            Err(StorageError::UnsupportedVersion(99))
        ));
    }

    #[test]
    fn save_over_corrupt_main_keeps_good_backup() {
        let dir = tempfile::tempdir().unwrap();
        save(dir.path(), &book_with("ดี", "")).unwrap();
        save(dir.path(), &book_with("ดีสอง", "")).unwrap();
        fs::write(dir.path().join(DATA_FILE), b"corrupt").unwrap();
        save(dir.path(), &book_with("ใหม่", "")).unwrap();
        let bak = fs::read_to_string(dir.path().join(BACKUP_FILE)).unwrap();
        assert!(bak.contains("ดี") && !bak.contains("corrupt"));
    }

    #[test]
    fn leftover_tmp_does_not_break_save_or_load() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("contacts.json.tmp"), b"half-writ").unwrap();
        assert!(matches!(load(dir.path()).unwrap(), LoadOutcome::Fresh(_)));
        save(dir.path(), &book_with("ก", "")).unwrap();
        assert_eq!(names(load(dir.path()).unwrap()), "ก");
        assert!(!dir.path().join("contacts.json.tmp").exists());
    }

    #[test]
    fn missing_main_with_good_backup_recovers() {
        let dir = tempfile::tempdir().unwrap();
        save(dir.path(), &book_with("ก", "")).unwrap();
        save(dir.path(), &book_with("ข", "")).unwrap();
        fs::remove_file(dir.path().join(DATA_FILE)).unwrap();
        assert!(matches!(
            load(dir.path()).unwrap(),
            LoadOutcome::RecoveredFromBackup(_)
        ));
    }

    #[test]
    fn save_refuses_to_overwrite_newer_schema_file() {
        let dir = tempfile::tempdir().unwrap();
        let (m, b) = (dir.path().join(DATA_FILE), dir.path().join(BACKUP_FILE));
        let newer = br#"{"schema_version": 99, "contacts": [], "future": true}"#;
        fs::write(&m, newer).unwrap();
        fs::write(&b, b"old-backup").unwrap();
        let r = save(dir.path(), &book_with("ก", ""));
        assert!(matches!(r, Err(StorageError::UnsupportedVersion(99))));
        assert_eq!(fs::read(&m).unwrap(), newer);
        assert_eq!(fs::read(&b).unwrap(), b"old-backup");
        for e in fs::read_dir(dir.path()).unwrap() {
            let n = e.unwrap().file_name().to_string_lossy().into_owned();
            assert!(!n.ends_with(".tmp"), "leftover {n}");
        }
    }
}
