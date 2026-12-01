use crate::model::{AddOutcome, Book, BookError, Contact, ContactInput};
use crate::search::search;
use crate::storage::{self, LoadOutcome, StorageError, DATA_FILE};
use serde::Serialize;
use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Notice {
    /// The main file was unreadable; the backup was loaded instead.
    RecoveredFromBackup,
    /// The data file disappeared while the app was running (sync client,
    /// manual tidy-up) and could not be written again right away (folder
    /// locked, no permission). Memory is kept; the next successful save
    /// (a change, or the next refresh) writes it again.
    DataFileMissing,
    /// The data file disappeared while the app was running and was written
    /// again from memory immediately. Nothing to do for the user.
    DataFileRestored,
    /// The data file was replaced by a damaged one while the app was running
    /// and a valid backup exists. Memory (newer than the backup) is kept; the
    /// next change writes it over the damaged file.
    DataFileDamaged,
}

impl Notice {
    /// Short stable code for the UI layer.
    pub fn code(self) -> &'static str {
        match self {
            Notice::RecoveredFromBackup => "recovered_from_backup",
            Notice::DataFileMissing => "data_file_missing",
            Notice::DataFileDamaged => "data_file_damaged",
            Notice::DataFileRestored => "data_file_restored",
        }
    }
}

#[derive(Debug)]
pub enum LibraryError {
    DataDirMissing,
    Corrupt,
    Book(BookError),
    Storage(StorageError),
}

impl LibraryError {
    /// Short stable code for the UI layer.
    pub fn code(&self) -> &'static str {
        match self {
            LibraryError::DataDirMissing => "data_dir_missing",
            LibraryError::Corrupt => "corrupt",
            LibraryError::Book(BookError::Empty) => "empty",
            LibraryError::Book(BookError::NotFound(_)) => "not_found",
            LibraryError::Book(BookError::EmailTakenBy(_)) => "email_taken",
            LibraryError::Storage(StorageError::UnsupportedVersion(_)) => "unsupported_version",
            LibraryError::Storage(_) => "io_error",
        }
    }
}

impl fmt::Display for LibraryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LibraryError::DataDirMissing => write!(f, "data folder is missing"),
            LibraryError::Corrupt => write!(f, "contacts file is corrupt and cannot be recovered"),
            LibraryError::Book(e) => e.fmt(f),
            LibraryError::Storage(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for LibraryError {}

impl From<BookError> for LibraryError {
    fn from(e: BookError) -> Self {
        LibraryError::Book(e)
    }
}

impl From<StorageError> for LibraryError {
    fn from(e: StorageError) -> Self {
        LibraryError::Storage(e)
    }
}

/// (mtime, length) of the data file. Length is included because mtime
/// granularity can hide same-second edits.
type Fingerprint = Option<(SystemTime, u64)>;

fn fingerprint(dir: &std::path::Path) -> Fingerprint {
    let meta = fs::metadata(dir.join(DATA_FILE)).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

/// True only when the data file is known not to exist (not when it merely
/// cannot be inspected right now).
fn data_file_not_found(dir: &Path) -> bool {
    matches!(fs::metadata(dir.join(DATA_FILE)), Err(e) if e.kind() == ErrorKind::NotFound)
}

pub struct Library {
    dir: PathBuf,
    book: Book,
    last_fp: Fingerprint,
    /// True once memory came from a good data file (or backup) or was saved:
    /// from then on memory is never replaced by an older copy and is written
    /// back if the data file disappears. Never cleared.
    memory_is_authoritative: bool,
    /// A `DataFileMissing` was reported and the file has not been written since.
    missing_reported: bool,
    /// Set by `refresh_if_changed` (once per occurrence); see `take_notice`.
    pending: Option<Notice>,
}

/// Load the book from `dir`; maps storage failures to library errors.
/// The flag is true when the book came from a file (main or backup), false
/// for a fresh empty book.
fn load_book(dir: &std::path::Path) -> Result<(Book, Option<Notice>, bool), LibraryError> {
    if !dir.is_dir() {
        return Err(LibraryError::DataDirMissing);
    }
    match storage::load(dir) {
        Ok(LoadOutcome::Fresh(b)) => Ok((b, None, false)),
        Ok(LoadOutcome::Loaded(b)) => Ok((b, None, true)),
        Ok(LoadOutcome::RecoveredFromBackup(b)) => Ok((b, Some(Notice::RecoveredFromBackup), true)),
        Err(StorageError::Corrupt) => Err(LibraryError::Corrupt),
        Err(e) => Err(e.into()),
    }
}

impl Library {
    pub fn open(dir: PathBuf) -> Result<(Library, Option<Notice>), LibraryError> {
        let fp = fingerprint(&dir);
        let (book, notice, from_file) = load_book(&dir)?;
        Ok((
            Library {
                dir,
                book,
                last_fp: fp,
                memory_is_authoritative: from_file,
                missing_reported: false,
                pending: None,
            },
            notice,
        ))
    }

    /// The data folder this library reads and writes.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Reload from disk if the data file changed since we last saw it. On
    /// any error the in-memory book is left as it was.
    ///
    /// Memory is never replaced by something older: once memory came from a
    /// good file or was saved, a data file that disappears is written again
    /// from memory at once (`DataFileRestored`; if that write fails,
    /// `DataFileMissing` and it is retried on later refreshes and saves), and
    /// a data file replaced by a damaged one while a valid backup exists
    /// keeps memory (`DataFileDamaged`; the next change writes over it).
    /// Notices are recorded once per occurrence for `take_notice`.
    pub fn refresh_if_changed(&mut self) -> Result<(), LibraryError> {
        if !self.dir.is_dir() {
            return Err(LibraryError::DataDirMissing);
        }
        let fp = fingerprint(&self.dir);
        if fp.is_none() && self.memory_is_authoritative {
            self.restore_missing_file();
            return Ok(());
        }
        if fp == self.last_fp {
            return Ok(());
        }
        let (book, notice, from_file) = load_book(&self.dir)?;
        self.last_fp = fp;
        if notice == Some(Notice::RecoveredFromBackup) && self.memory_is_authoritative {
            self.pending = Some(Notice::DataFileDamaged);
            return Ok(());
        }
        self.book = book;
        self.memory_is_authoritative |= from_file;
        if notice.is_some() {
            self.pending = notice;
        }
        Ok(())
    }

    /// The data file is gone (or cannot be seen) while memory is
    /// authoritative: write memory back if it is really gone. Never fails:
    /// on a failed write memory stays and the next refresh or change retries.
    fn restore_missing_file(&mut self) {
        if !data_file_not_found(&self.dir) {
            // It exists but cannot be inspected right now: never write over it.
            return;
        }
        let new_occurrence = self.last_fp.is_some();
        match storage::save(&self.dir, &self.book) {
            Ok(()) => {
                self.last_fp = fingerprint(&self.dir);
                // Silent when nothing was reported (e.g. opened from the backup
                // because the main file was missing: that notice already went out).
                if new_occurrence || self.missing_reported {
                    self.pending = Some(Notice::DataFileRestored);
                }
                self.missing_reported = false;
            }
            Err(_) => {
                self.last_fp = None;
                if new_occurrence {
                    self.pending = Some(Notice::DataFileMissing);
                    self.missing_reported = true;
                }
            }
        }
    }

    /// The notice recorded by the last refresh that produced one, if not yet taken.
    pub fn take_notice(&mut self) -> Option<Notice> {
        self.pending.take()
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<Contact> {
        search(&self.book, query, limit)
            .into_iter()
            .cloned()
            .collect()
    }

    pub fn add(&mut self, input: ContactInput) -> Result<AddOutcome, LibraryError> {
        self.mutate(|b| b.add(input))
    }

    pub fn update(&mut self, id: &str, input: ContactInput) -> Result<Contact, LibraryError> {
        self.mutate(|b| b.update(id, input))
    }

    pub fn delete(&mut self, id: &str) -> Result<(), LibraryError> {
        self.mutate(|b| b.delete(id))
    }

    /// Pick up external edits, apply `f`, save immediately; roll memory back
    /// if the save fails so it never differs from disk.
    fn mutate<T>(
        &mut self,
        f: impl FnOnce(&mut Book) -> Result<T, BookError>,
    ) -> Result<T, LibraryError> {
        self.refresh_if_changed()?;
        let before = self.book.clone();
        let out = f(&mut self.book)?;
        if self.book == before {
            return Ok(out);
        }
        match storage::save(&self.dir, &self.book) {
            Ok(()) => {
                self.last_fp = fingerprint(&self.dir);
                self.memory_is_authoritative = true;
                self.missing_reported = false;
                Ok(out)
            }
            Err(e) => {
                self.book = before;
                Err(e.into())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AddOutcome, Book, Contact, ContactInput};
    use crate::storage::{self, BACKUP_FILE, DATA_FILE};
    use std::fs;

    fn input(name: &str, email: &str) -> ContactInput {
        ContactInput {
            name: name.into(),
            emails: vec![email.into()],
            ..Default::default()
        }
    }

    fn open(dir: &std::path::Path) -> (Library, Option<Notice>) {
        Library::open(dir.to_path_buf()).unwrap()
    }

    fn names(lib: &Library) -> Vec<String> {
        lib.search("", 100).into_iter().map(|c| c.name).collect()
    }

    #[test]
    fn add_persists_and_reopens() {
        let dir = tempfile::tempdir().unwrap();
        let (mut lib, notice) = open(dir.path());
        assert!(notice.is_none());
        assert!(!dir.path().join(DATA_FILE).exists());
        let AddOutcome::Added(c) = lib.add(input("สมชาย ใจดี", "somchai@acme.test")).unwrap()
        else {
            panic!("expected Added")
        };
        let (lib2, _) = open(dir.path());
        assert_eq!(lib2.search("สมชาย", 10), vec![c.clone()]);
        let mut lib2 = lib2;
        let u = lib2
            .update(&c.id, input("Somchai", "somchai@acme.test"))
            .unwrap();
        assert_eq!(open(dir.path()).0.search("somchai", 10), vec![u]);
        lib2.delete(&c.id).unwrap();
        assert!(names(&open(dir.path()).0).is_empty());
    }

    #[test]
    fn external_change_is_picked_up() {
        let dir = tempfile::tempdir().unwrap();
        let (mut lib, _) = open(dir.path());
        lib.add(input("A", "a@x.test")).unwrap();
        lib.refresh_if_changed().unwrap();
        assert_eq!(names(&lib), vec!["A"]);
        let mut book = Book::default();
        book.contacts.push(Contact {
            id: "ext".into(),
            name: "Externally Added Person".into(),
            ..Default::default()
        });
        storage::save(dir.path(), &book).unwrap();
        lib.refresh_if_changed().unwrap();
        assert_eq!(names(&lib), vec!["Externally Added Person"]);
    }

    #[test]
    fn missing_dir_reports_data_dir_missing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data");
        fs::create_dir(&path).unwrap();
        let (mut lib, _) = Library::open(path.clone()).unwrap();
        lib.add(input("A", "a@x.test")).unwrap();
        fs::remove_dir_all(&path).unwrap();
        assert!(matches!(
            lib.refresh_if_changed(),
            Err(LibraryError::DataDirMissing)
        ));
        assert!(matches!(
            lib.add(input("B", "b@x.test")),
            Err(LibraryError::DataDirMissing)
        ));
    }

    #[test]
    fn open_missing_dir_does_not_create_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nope");
        assert!(matches!(
            Library::open(path.clone()),
            Err(LibraryError::DataDirMissing)
        ));
        assert!(!path.exists());
    }

    #[test]
    fn open_with_corrupt_main_returns_recovered_notice() {
        let dir = tempfile::tempdir().unwrap();
        let mut a = Book::default();
        a.contacts.push(Contact {
            id: "1".into(),
            name: "Old".into(),
            ..Default::default()
        });
        storage::save(dir.path(), &a).unwrap();
        storage::save(dir.path(), &Book::default()).unwrap();
        fs::write(dir.path().join(DATA_FILE), b"{ broken").unwrap();
        let (lib, notice) = open(dir.path());
        assert_eq!(notice, Some(Notice::RecoveredFromBackup));
        assert_eq!(names(&lib), vec!["Old"]);
        assert_eq!(fs::read(dir.path().join(DATA_FILE)).unwrap(), b"{ broken");
    }

    #[test]
    fn open_with_unrecoverable_files_errors_and_leaves_them() {
        let dir = tempfile::tempdir().unwrap();
        let (m, b) = (dir.path().join(DATA_FILE), dir.path().join(BACKUP_FILE));
        fs::write(&m, b"garbage").unwrap();
        fs::write(&b, b"also garbage").unwrap();
        assert!(matches!(
            Library::open(dir.path().to_path_buf()),
            Err(LibraryError::Corrupt)
        ));
        assert_eq!(fs::read(&m).unwrap(), b"garbage");
        assert_eq!(fs::read(&b).unwrap(), b"also garbage");
    }

    #[test]
    fn open_with_newer_schema_errors_and_leaves_file() {
        let dir = tempfile::tempdir().unwrap();
        let m = dir.path().join(DATA_FILE);
        let newer = br#"{"schema_version": 99, "contacts": []}"#;
        fs::write(&m, newer).unwrap();
        let err = Library::open(dir.path().to_path_buf()).err().unwrap();
        assert_eq!(err.code(), "unsupported_version");
        assert_eq!(fs::read(&m).unwrap(), newer);
    }

    #[test]
    fn refresh_with_corrupt_file_keeps_memory_and_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let (mut lib, _) = open(dir.path());
        lib.add(input("A", "a@x.test")).unwrap();
        let m = dir.path().join(DATA_FILE);
        fs::write(&m, b"x").unwrap();
        fs::remove_file(dir.path().join(BACKUP_FILE)).ok();
        assert!(matches!(
            lib.refresh_if_changed(),
            Err(LibraryError::Corrupt)
        ));
        assert_eq!(names(&lib), vec!["A"]);
        assert!(matches!(
            lib.add(input("B", "b@x.test")),
            Err(LibraryError::Corrupt)
        ));
        assert_eq!(fs::read(&m).unwrap(), b"x");
    }

    fn seed_two(dir: &std::path::Path) -> Library {
        let (mut lib, _) = open(dir);
        lib.add(input("A", "a@x.test")).unwrap();
        // Second save: main has A+B, the backup has A only.
        lib.add(input("B", "b@x.test")).unwrap();
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), None);
        lib
    }

    fn file_names(dir: &std::path::Path) -> Vec<String> {
        let (lib, _) = open(dir);
        let mut n = names(&lib);
        n.sort();
        n
    }

    fn sorted(lib: &Library) -> Vec<String> {
        let mut n = names(lib);
        n.sort();
        n
    }

    /// A directory squatting on the temp file name makes every save fail.
    fn block_saves(dir: &std::path::Path) -> std::path::PathBuf {
        let blocker = dir.join("contacts.json.tmp");
        fs::create_dir(&blocker).unwrap();
        blocker
    }

    #[test]
    fn both_files_removed_keeps_memory_and_saves_it_again_immediately() {
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        fs::remove_file(dir.path().join(DATA_FILE)).unwrap();
        fs::remove_file(dir.path().join(BACKUP_FILE)).unwrap();
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileRestored));
        assert!(
            dir.path().join(DATA_FILE).exists(),
            "re-saved without waiting for a change"
        );
        assert_eq!(sorted(&lib), vec!["A", "B"]);
        // Reported once per occurrence.
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), None);
        // Quit and reopen without any change: everything is still there.
        drop(lib);
        assert_eq!(file_names(dir.path()), vec!["A", "B"]);
    }

    #[test]
    fn main_removed_with_backup_left_keeps_memory_not_backup() {
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        fs::remove_file(dir.path().join(DATA_FILE)).unwrap();
        assert!(dir.path().join(BACKUP_FILE).exists());
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileRestored));
        assert_eq!(
            sorted(&lib),
            vec!["A", "B"],
            "memory must not revert to the backup"
        );
        // The main file is written again right away, from memory.
        let main = storage::load(dir.path()).unwrap();
        let storage::LoadOutcome::Loaded(book) = main else {
            panic!("main file should be back")
        };
        assert_eq!(book.contacts.len(), 2);
        lib.add(input("C", "c@x.test")).unwrap();
        assert_eq!(file_names(dir.path()), vec!["A", "B", "C"]);
    }

    #[test]
    fn main_removed_notice_survives_a_mutation_that_triggers_the_refresh() {
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        fs::remove_file(dir.path().join(DATA_FILE)).unwrap();
        lib.add(input("C", "c@x.test")).unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileRestored));
        assert_eq!(file_names(dir.path()), vec!["A", "B", "C"]);
    }

    #[test]
    fn failed_resave_keeps_memory_reports_missing_and_a_later_add_saves_all() {
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        fs::remove_file(dir.path().join(DATA_FILE)).unwrap();
        fs::remove_file(dir.path().join(BACKUP_FILE)).unwrap();
        let blocker = block_saves(dir.path());
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileMissing));
        assert!(!dir.path().join(DATA_FILE).exists());
        assert_eq!(sorted(&lib), vec!["A", "B"]);
        // Reported once, and refreshing never turns into a hard error.
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), None);
        assert_eq!(lib.search("", 10).len(), 2);
        fs::remove_dir(&blocker).unwrap();
        lib.add(input("C", "c@x.test")).unwrap();
        assert_eq!(file_names(dir.path()), vec!["A", "B", "C"]);
    }

    #[test]
    fn failed_resave_is_retried_on_a_later_refresh() {
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        fs::remove_file(dir.path().join(DATA_FILE)).unwrap();
        fs::remove_file(dir.path().join(BACKUP_FILE)).unwrap();
        let blocker = block_saves(dir.path());
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileMissing));
        fs::remove_dir(&blocker).unwrap();
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileRestored));
        drop(lib);
        assert_eq!(file_names(dir.path()), vec!["A", "B"]);
    }

    #[test]
    fn deleted_then_damaged_file_keeps_memory_and_never_uses_backup() {
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        let blocker = block_saves(dir.path());
        fs::remove_file(dir.path().join(DATA_FILE)).unwrap();
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileMissing));
        fs::remove_dir(&blocker).unwrap();
        // A sync client puts back a damaged file; the backup (A only) is valid.
        fs::write(dir.path().join(DATA_FILE), b"{ broken by a sync client").unwrap();
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileDamaged));
        assert_eq!(
            sorted(&lib),
            vec!["A", "B"],
            "memory must not revert to the backup"
        );
        lib.add(input("C", "c@x.test")).unwrap();
        assert_eq!(file_names(dir.path()), vec!["A", "B", "C"]);
    }

    #[test]
    fn removed_folder_is_data_dir_missing_and_memory_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data");
        fs::create_dir(&path).unwrap();
        let mut lib = seed_two(&path);
        fs::remove_dir_all(&path).unwrap();
        assert!(matches!(
            lib.refresh_if_changed(),
            Err(LibraryError::DataDirMissing)
        ));
        assert_eq!(sorted(&lib), vec!["A", "B"]);
        assert!(
            !path.exists(),
            "nothing is written while the folder is gone"
        );
        // The folder comes back (USB drive plugged in again): memory is saved.
        fs::create_dir(&path).unwrap();
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileRestored));
        assert_eq!(file_names(&path), vec!["A", "B"]);
    }

    #[test]
    fn opened_from_backup_with_main_missing_writes_main_without_a_second_notice() {
        let dir = tempfile::tempdir().unwrap();
        drop(seed_two(dir.path()));
        fs::remove_file(dir.path().join(DATA_FILE)).unwrap();
        let (mut lib, notice) = open(dir.path());
        assert_eq!(notice, Some(Notice::RecoveredFromBackup));
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), None);
        assert!(dir.path().join(DATA_FILE).exists());
        assert_eq!(names(&lib), vec!["A"]);
    }

    #[test]
    fn main_removed_after_fresh_open_is_not_reported() {
        let dir = tempfile::tempdir().unwrap();
        let (mut lib, _) = open(dir.path());
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), None);
    }

    #[test]
    fn refresh_with_corrupt_main_and_valid_backup_keeps_memory_and_notifies() {
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        fs::write(dir.path().join(DATA_FILE), b"{ broken by a sync client").unwrap();
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileDamaged));
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), None);
        let mut n = names(&lib);
        n.sort();
        // Memory (A+B) is newer than the backup (A only): keep it.
        assert_eq!(n, vec!["A", "B"]);
        lib.add(input("C", "c@x.test")).unwrap();
        assert_eq!(file_names(dir.path()), vec!["A", "B", "C"]);
    }

    #[test]
    fn refresh_recovering_from_backup_before_any_main_was_seen_uses_backup_and_notifies() {
        let dir = tempfile::tempdir().unwrap();
        let (mut lib, _) = open(dir.path());
        // A sync client delivers a backup and a broken main file.
        let other = tempfile::tempdir().unwrap();
        let (mut writer, _) = open(other.path());
        writer.add(input("Synced", "synced@x.test")).unwrap();
        fs::copy(other.path().join(DATA_FILE), dir.path().join(BACKUP_FILE)).unwrap();
        fs::write(dir.path().join(DATA_FILE), b"{ half written").unwrap();
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::RecoveredFromBackup));
        assert_eq!(names(&lib), vec!["Synced"]);
    }

    #[test]
    fn failed_save_rolls_back_memory() {
        let dir = tempfile::tempdir().unwrap();
        let (mut lib, _) = open(dir.path());
        let AddOutcome::Added(a) = lib.add(input("A", "a@x.test")).unwrap() else {
            panic!("expected Added")
        };
        // A directory squatting on the temp file name makes every save fail.
        fs::create_dir(dir.path().join("contacts.json.tmp")).unwrap();
        assert!(matches!(
            lib.add(input("B", "b@x.test")),
            Err(LibraryError::Storage(_))
        ));
        assert_eq!(names(&lib), vec!["A"]);
        assert!(lib.update(&a.id, input("Z", "a@x.test")).is_err());
        assert_eq!(names(&lib), vec!["A"]);
        assert!(lib.delete(&a.id).is_err());
        assert_eq!(names(&lib), vec!["A"]);
    }

    #[test]
    fn book_errors_pass_through() {
        let dir = tempfile::tempdir().unwrap();
        let (mut lib, _) = open(dir.path());
        assert!(matches!(
            lib.add(ContactInput::default()),
            Err(LibraryError::Book(BookError::Empty))
        ));
        assert!(matches!(
            lib.delete("nope"),
            Err(LibraryError::Book(BookError::NotFound(_)))
        ));
        assert!(!dir.path().join(DATA_FILE).exists());
    }

    #[test]
    fn error_codes_and_notice_json() {
        use std::io;
        let cases: Vec<(LibraryError, &str)> = vec![
            (LibraryError::DataDirMissing, "data_dir_missing"),
            (LibraryError::Corrupt, "corrupt"),
            (BookError::Empty.into(), "empty"),
            (BookError::NotFound("x".into()).into(), "not_found"),
            (BookError::EmailTakenBy("x".into()).into(), "email_taken"),
            (
                StorageError::UnsupportedVersion(9).into(),
                "unsupported_version",
            ),
            (StorageError::Io(io::Error::other("e")).into(), "io_error"),
            (StorageError::Corrupt.into(), "io_error"),
        ];
        for (e, code) in cases {
            assert_eq!(e.code(), code, "{e}");
            assert!(!e.to_string().is_empty());
        }
        for n in [
            Notice::RecoveredFromBackup,
            Notice::DataFileMissing,
            Notice::DataFileDamaged,
            Notice::DataFileRestored,
        ] {
            assert_eq!(serde_json::to_value(n).unwrap(), n.code());
        }
        assert_eq!(Notice::DataFileMissing.code(), "data_file_missing");
        assert_eq!(Notice::DataFileRestored.code(), "data_file_restored");
    }
}
