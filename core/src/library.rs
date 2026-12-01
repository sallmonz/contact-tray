use crate::config::CopyError;
use crate::model::{AddOutcome, Book, BookError, Contact, ContactInput};
use crate::search::search;
use crate::storage::{self, LoadOutcome, StorageError, BACKUP_FILE, DATA_FILE};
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
    /// and a valid backup exists, and the damaged file could not be set aside
    /// and replaced from memory right away (`DataFileDamagedRestored` is the
    /// normal case). Memory is kept. With a usable backup the next change
    /// writes over the damaged file; without one the repair is retried on
    /// every refresh and changes are refused until it works.
    DataFileDamaged,
    /// The data file was replaced by a damaged one while the app was running.
    /// The damaged file was kept beside it as `contacts.damaged-<UTC>.json`
    /// and memory was saved again as the data file.
    DataFileDamagedRestored,
}

impl Notice {
    /// Short stable code for the UI layer.
    pub fn code(self) -> &'static str {
        match self {
            Notice::RecoveredFromBackup => "recovered_from_backup",
            Notice::DataFileMissing => "data_file_missing",
            Notice::DataFileDamaged => "data_file_damaged",
            Notice::DataFileRestored => "data_file_restored",
            Notice::DataFileDamagedRestored => "data_file_damaged_restored",
        }
    }
}

#[derive(Debug)]
pub enum LibraryError {
    DataDirMissing,
    Corrupt,
    /// A change was refused: the data file is damaged, no usable backup
    /// exists, and it could not be set aside and replaced from memory yet.
    /// Memory is kept; the repair is retried on the next refresh.
    DamagedFileNotRepaired,
    Book(BookError),
    Storage(StorageError),
}

impl LibraryError {
    /// Short stable code for the UI layer.
    pub fn code(&self) -> &'static str {
        match self {
            LibraryError::DataDirMissing => "data_dir_missing",
            LibraryError::Corrupt => "corrupt",
            LibraryError::DamagedFileNotRepaired => "data_file_repair_failed",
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
            LibraryError::DamagedFileNotRepaired => {
                write!(
                    f,
                    "damaged data file could not be repaired yet; change not saved"
                )
            }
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
    /// Fingerprint of a damaged data file whose repair failed: reported once;
    /// with a usable backup it is not retried for that same file.
    damaged_failed_fp: Fingerprint,
    /// Set by `refresh_if_changed` (once per occurrence); see `take_notice`.
    pending: Option<Notice>,
    /// Fault injection for tests only; the field does not exist in release
    /// builds (`cfg(test)`), so it cannot change their behavior.
    #[cfg(test)]
    hooks: TestHooks,
}

/// Test-only fault injection points (see `Library::hooks`).
#[cfg(test)]
#[derive(Default)]
struct TestHooks {
    /// Make `put_back_damaged` fail (e.g. antivirus holding the new copy).
    fail_put_back: bool,
    /// Runs in `refresh_if_changed` between the fingerprint check and the read.
    before_load: Option<fn(&Path)>,
}

/// Result of `Library::replace_damaged_file`.
enum Repair {
    /// Set aside and memory saved.
    Done,
    /// Nothing changed on disk (the damaged file is in place).
    Failed,
    /// Set aside but not saved, and putting it back failed: no main file.
    MainMissing,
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
                damaged_failed_fp: None,
                pending: None,
                #[cfg(test)]
                hooks: TestHooks::default(),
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
    /// a data file replaced by a damaged one is set aside as
    /// `contacts.damaged-<UTC>.json` and memory saved in its place
    /// (`DataFileDamagedRestored`; if that fails, memory is kept,
    /// `DataFileDamaged` is reported once and, without a usable backup, the
    /// repair is retried on every refresh). Authoritative memory is never
    /// replaced by an empty book. A newer-schema file is never moved or
    /// overwritten (`unsupported_version`).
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
        // A cached repair failure is honored only while a usable backup
        // exists; otherwise every refresh (and so every change) retries.
        let retry_repair =
            fp.is_some() && fp == self.damaged_failed_fp && !storage::backup_is_usable(&self.dir);
        if fp == self.last_fp && !retry_repair {
            return Ok(());
        }
        if self.memory_is_authoritative && storage::main_is_damaged(&self.dir) {
            self.handle_damaged_file(fp);
            return Ok(());
        }
        #[cfg(test)]
        if let Some(hook) = self.hooks.before_load {
            hook(&self.dir);
        }
        let (book, notice, from_file) = load_book(&self.dir)?;
        if self.memory_is_authoritative && !from_file {
            // The file vanished after the fingerprint check: never replace
            // memory with an empty book; write memory back instead.
            self.restore_missing_file();
            return Ok(());
        }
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

    /// The data file (fingerprint `fp`) is damaged while memory is
    /// authoritative. Memory is always kept; never fails.
    ///
    /// - Try to set it aside and save memory (`replace_damaged_file`).
    /// - With a usable backup, a failed attempt is reported once
    ///   (`DataFileDamaged`) and not retried for this file; the next change
    ///   writes over it (quitting would reopen the older backup, so the
    ///   notice asks for a change).
    /// - Without a usable backup, memory is the only good copy: the repair is
    ///   retried on every refresh (each search, change or folder move) until
    ///   it works, and `mutate` refuses to write over the damaged file. A
    ///   failed attempt leaves no copy behind (the file is put back).
    fn handle_damaged_file(&mut self, fp: Fingerprint) {
        let backup_ok = storage::backup_is_usable(&self.dir);
        let first_time = fp != self.damaged_failed_fp;
        if first_time || !backup_ok {
            match self.replace_damaged_file() {
                Repair::Done => {
                    self.damaged_failed_fp = None;
                    return;
                }
                Repair::Failed => {}
                Repair::MainMissing => {
                    // Set aside, but neither saved nor put back: the main file
                    // is gone now and the next refresh writes memory back
                    // (`restore_missing_file`).
                    if first_time {
                        self.pending = Some(Notice::DataFileDamaged);
                    }
                    self.damaged_failed_fp = fp;
                    return;
                }
            }
        }
        if first_time {
            self.pending = Some(Notice::DataFileDamaged);
        }
        self.damaged_failed_fp = fp;
        if backup_ok {
            self.last_fp = fp;
        }
    }

    /// Keep the damaged file beside it as `contacts.damaged-<UTC>.json` and
    /// save memory as the data file. The backup is not rotated (there is no
    /// main file at save time). If the save fails the damaged file is put
    /// back; if that fails too the main file is left missing (`MainMissing`).
    fn replace_damaged_file(&mut self) -> Repair {
        let stamp = chrono::Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
        let Ok(aside) = storage::set_aside_damaged(&self.dir, &stamp) else {
            return Repair::Failed;
        };
        if storage::save(&self.dir, &self.book).is_ok() {
            self.last_fp = fingerprint(&self.dir);
            self.missing_reported = false;
            self.pending = Some(Notice::DataFileDamagedRestored);
            return Repair::Done;
        }
        #[cfg(test)]
        let put_back = if self.hooks.fail_put_back {
            Err(std::io::Error::other("injected put-back failure"))
        } else {
            storage::put_back_damaged(&self.dir, &aside)
        };
        #[cfg(not(test))]
        let put_back = storage::put_back_damaged(&self.dir, &aside);
        match put_back {
            Ok(()) => Repair::Failed,
            Err(_) => Repair::MainMissing,
        }
    }

    /// Write the current book (memory, not the files on disk) into the
    /// folder `to`, for "Change data folder". Refuses with `TargetHasData`
    /// if `to` already has `contacts.json` or `contacts.json.bak`; creates
    /// `to` if needed. Saves twice so the new folder also gets a valid
    /// `contacts.json.bak` (the same content). On failure only the data and
    /// backup files this call created are removed; other files in `to` and
    /// the source folder are never touched.
    pub fn export_to(&self, to: &Path) -> Result<(), CopyError> {
        let (main, bak) = (to.join(DATA_FILE), to.join(BACKUP_FILE));
        if main.exists() || bak.exists() {
            return Err(CopyError::TargetHasData);
        }
        fs::create_dir_all(to)?;
        // Checked again after creating: the folder may have existed already.
        if main.exists() || bak.exists() {
            return Err(CopyError::TargetHasData);
        }
        let written = storage::save(to, &self.book).and_then(|()| storage::save(to, &self.book));
        if let Err(e) = written {
            let _ = fs::remove_file(&main);
            let _ = fs::remove_file(&bak);
            return Err(match e {
                StorageError::Io(e) => CopyError::Io(e),
                other => CopyError::Io(std::io::Error::other(other.to_string())),
            });
        }
        Ok(())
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
        if self.memory_is_authoritative
            && storage::main_is_damaged(&self.dir)
            && !storage::backup_is_usable(&self.dir)
        {
            // The repair just failed and memory is the only good copy: do not
            // write over the damaged file (the next refresh retries the repair).
            return Err(LibraryError::DamagedFileNotRepaired);
        }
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
    use crate::config::CopyError;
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
    fn refresh_with_corrupt_file_and_no_backup_keeps_memory_and_the_damaged_copy() {
        let dir = tempfile::tempdir().unwrap();
        let (mut lib, _) = open(dir.path());
        lib.add(input("A", "a@x.test")).unwrap();
        let m = dir.path().join(DATA_FILE);
        fs::write(&m, b"x").unwrap();
        fs::remove_file(dir.path().join(BACKUP_FILE)).ok();
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileDamagedRestored));
        assert_eq!(names(&lib), vec!["A"]);
        let copies = damaged_copies(dir.path());
        assert_eq!(copies.len(), 1);
        assert_eq!(fs::read(dir.path().join(&copies[0])).unwrap(), b"x");
        assert!(!dir.path().join(BACKUP_FILE).exists());
        lib.add(input("B", "b@x.test")).unwrap();
        assert_eq!(file_names(dir.path()), vec!["A", "B"]);
    }

    #[test]
    fn refresh_with_corrupt_file_and_no_backup_before_any_file_was_seen_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let (mut lib, _) = open(dir.path());
        let m = dir.path().join(DATA_FILE);
        fs::write(&m, b"x").unwrap();
        assert!(matches!(
            lib.refresh_if_changed(),
            Err(LibraryError::Corrupt)
        ));
        assert!(matches!(
            lib.add(input("B", "b@x.test")),
            Err(LibraryError::Corrupt)
        ));
        assert_eq!(fs::read(&m).unwrap(), b"x");
        assert!(damaged_copies(dir.path()).is_empty());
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
        assert_eq!(lib.take_notice(), Some(Notice::DataFileDamagedRestored));
        assert_eq!(
            sorted(&lib),
            vec!["A", "B"],
            "memory must not revert to the backup"
        );
        assert_eq!(file_names(dir.path()), vec!["A", "B"]);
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
        assert_eq!(lib.take_notice(), Some(Notice::DataFileDamagedRestored));
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), None);
        let mut n = names(&lib);
        n.sort();
        // Memory (A+B) is newer than the backup (A only): keep it.
        assert_eq!(n, vec!["A", "B"]);
        lib.add(input("C", "c@x.test")).unwrap();
        assert_eq!(file_names(dir.path()), vec!["A", "B", "C"]);
    }

    /// Names of the `contacts.damaged-*.json` copies in `dir`, sorted.
    fn damaged_copies(dir: &std::path::Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with("contacts.damaged-") && n.ends_with(".json"))
            .collect();
        v.sort();
        v
    }

    fn backup_names(dir: &std::path::Path) -> Vec<String> {
        let tmp = tempfile::tempdir().unwrap();
        fs::copy(dir.join(BACKUP_FILE), tmp.path().join(DATA_FILE)).unwrap();
        file_names(tmp.path())
    }

    fn assert_damaged_restored(garbage: &[u8]) {
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        fs::write(dir.path().join(DATA_FILE), garbage).unwrap();
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileDamagedRestored));
        assert_eq!(sorted(&lib), vec!["A", "B"]);
        // The main file holds memory again, straight away.
        let storage::LoadOutcome::Loaded(book) = storage::load(dir.path()).unwrap() else {
            panic!("main file should be readable again")
        };
        assert_eq!(book.contacts.len(), 2);
        // The damaged file is kept beside it, byte for byte.
        let copies = damaged_copies(dir.path());
        assert_eq!(copies.len(), 1, "{copies:?}");
        assert_eq!(fs::read(dir.path().join(&copies[0])).unwrap(), garbage);
        // The backup was not touched (still A only).
        assert_eq!(backup_names(dir.path()), vec!["A"]);
        // Reported once.
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), None);
    }

    #[test]
    fn damaged_main_is_kept_aside_and_memory_saved_again_immediately() {
        assert_damaged_restored(b"{ broken by a sync client");
    }

    #[test]
    fn empty_main_is_kept_aside_and_memory_saved_again_immediately() {
        assert_damaged_restored(b"");
    }

    #[test]
    fn damaged_main_then_quit_and_reopen_keeps_every_contact() {
        // The reproduction: memory [A,B], main damaged, .bak = [A].
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        fs::write(dir.path().join(DATA_FILE), b"\x00\x00garbage").unwrap();
        lib.refresh_if_changed().unwrap();
        drop(lib);
        let (lib, notice) = open(dir.path());
        assert_eq!(notice, None, "not opened from the older backup");
        assert_eq!(sorted(&lib), vec!["A", "B"]);
    }

    #[test]
    fn damaged_copy_name_never_overwrites_an_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let stamp = "20261201T101500Z";
        let first = dir.path().join(format!("contacts.damaged-{stamp}.json"));
        fs::write(&first, b"older damaged copy").unwrap();
        fs::write(dir.path().join(DATA_FILE), b"new garbage").unwrap();
        let aside = storage::set_aside_damaged(dir.path(), stamp).unwrap();
        assert_eq!(
            aside.file_name().unwrap().to_string_lossy(),
            format!("contacts.damaged-{stamp}-2.json")
        );
        assert_eq!(fs::read(&first).unwrap(), b"older damaged copy");
        assert_eq!(fs::read(&aside).unwrap(), b"new garbage");
        assert!(!dir.path().join(DATA_FILE).exists());
        // A third one gets the next number.
        fs::write(dir.path().join(DATA_FILE), b"third").unwrap();
        let third = storage::set_aside_damaged(dir.path(), stamp).unwrap();
        assert!(third.ends_with(format!("contacts.damaged-{stamp}-3.json")));
        assert_eq!(fs::read(&aside).unwrap(), b"new garbage");
    }

    #[test]
    fn damaged_main_with_a_failing_save_keeps_memory_and_files_as_they_were() {
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        let m = dir.path().join(DATA_FILE);
        fs::write(&m, b"{ broken").unwrap();
        let blocker = block_saves(dir.path());
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileDamaged));
        assert_eq!(sorted(&lib), vec!["A", "B"]);
        // Nothing written: the damaged file is back in place, no copy left.
        assert_eq!(fs::read(&m).unwrap(), b"{ broken");
        assert!(damaged_copies(dir.path()).is_empty());
        assert_eq!(backup_names(dir.path()), vec!["A"]);
        // Reported once, never a hard error, and no retry for the same file.
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), None);
        assert!(damaged_copies(dir.path()).is_empty());
        fs::remove_dir(&blocker).unwrap();
        lib.add(input("C", "c@x.test")).unwrap();
        assert_eq!(file_names(dir.path()), vec!["A", "B", "C"]);
    }

    #[cfg(unix)]
    #[test]
    fn damaged_main_in_a_read_only_folder_keeps_memory_and_reports_damaged() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        let m = dir.path().join(DATA_FILE);
        fs::write(&m, b"{ broken").unwrap();
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o555)).unwrap();
        if fs::write(dir.path().join("probe"), "x").is_ok() {
            let _ = fs::remove_file(dir.path().join("probe"));
            fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755)).unwrap();
            eprintln!("skipping read-only damaged test: permissions not enforced (root?)");
            return;
        }
        let first = lib.refresh_if_changed();
        let notice = lib.take_notice();
        let second = lib.refresh_if_changed();
        let again = lib.take_notice();
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755)).unwrap();
        assert!(first.is_ok() && second.is_ok());
        assert_eq!(notice, Some(Notice::DataFileDamaged));
        assert_eq!(again, None);
        assert_eq!(fs::read(&m).unwrap(), b"{ broken");
        assert!(damaged_copies(dir.path()).is_empty());
        assert_eq!(sorted(&lib), vec!["A", "B"]);
    }

    /// A library holding A and B from a single save: there is no `.bak`.
    fn seed_without_backup(dir: &std::path::Path) -> Library {
        let mut book = Book::default();
        for (id, name) in [("a", "A"), ("b", "B")] {
            book.contacts.push(Contact {
                id: id.into(),
                name: name.into(),
                ..Default::default()
            });
        }
        storage::save(dir, &book).unwrap();
        assert!(!dir.join(BACKUP_FILE).exists());
        let (lib, notice) = open(dir);
        assert_eq!(notice, None);
        lib
    }

    #[test]
    fn double_failure_never_empties_memory_or_writes_an_empty_file() {
        // T1: set-aside works, save fails, putting the file back fails too.
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_without_backup(dir.path());
        let m = dir.path().join(DATA_FILE);
        fs::write(&m, b"{ broken").unwrap();
        let blocker = block_saves(dir.path());
        lib.hooks.fail_put_back = true;
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileDamaged));
        assert_eq!(sorted(&lib), vec!["A", "B"], "memory must never be emptied");
        assert!(!m.exists(), "no (empty) data file was written");
        let copies = damaged_copies(dir.path());
        assert_eq!(copies.len(), 1);
        assert_eq!(fs::read(dir.path().join(&copies[0])).unwrap(), b"{ broken");
        // Still blocked: refreshing keeps memory and writes nothing.
        lib.refresh_if_changed().unwrap();
        assert_eq!(sorted(&lib), vec!["A", "B"]);
        assert!(!m.exists());
        // The fault clears: the next refresh writes memory back.
        lib.hooks.fail_put_back = false;
        fs::remove_dir(&blocker).unwrap();
        lib.refresh_if_changed().unwrap();
        assert_eq!(sorted(&lib), vec!["A", "B"]);
        assert_eq!(damaged_copies(dir.path()), copies);
        assert_eq!(fs::read(dir.path().join(&copies[0])).unwrap(), b"{ broken");
        drop(lib);
        assert_eq!(file_names(dir.path()), vec!["A", "B"]);
    }

    #[test]
    fn file_vanishing_between_check_and_read_never_replaces_memory_with_empty() {
        // T2: the general guard against a Fresh book replacing authoritative memory.
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        // A valid external change makes the fingerprint differ...
        let mut other = Book::default();
        other.contacts.push(Contact {
            id: "x".into(),
            name: "X".into(),
            ..Default::default()
        });
        storage::save(dir.path(), &other).unwrap();
        // ...and both files vanish just before the read.
        lib.hooks.before_load = Some(|d| {
            fs::remove_file(d.join(DATA_FILE)).unwrap();
            fs::remove_file(d.join(BACKUP_FILE)).unwrap();
        });
        lib.refresh_if_changed().unwrap();
        lib.hooks.before_load = None;
        assert_eq!(
            sorted(&lib),
            vec!["A", "B"],
            "never replaced by an empty book"
        );
        // Memory is written back, never an empty file.
        lib.refresh_if_changed().unwrap();
        drop(lib);
        assert_eq!(file_names(dir.path()), vec!["A", "B"]);
    }

    fn assert_no_backup_repair_retried(repair_by_add: bool) {
        // T3: no `.bak`, saves blocked, garbage main.
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_without_backup(dir.path());
        let m = dir.path().join(DATA_FILE);
        fs::write(&m, b"garbage").unwrap();
        let blocker = block_saves(dir.path());
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileDamaged));
        assert_eq!(sorted(&lib), vec!["A", "B"]);
        // Failed attempts leave no copy behind and never write over the file.
        for _ in 0..3 {
            lib.refresh_if_changed().unwrap();
            assert!(lib.add(input("C", "c@x.test")).is_err());
        }
        assert_eq!(lib.take_notice(), None, "reported once");
        assert!(damaged_copies(dir.path()).is_empty());
        assert_eq!(fs::read(&m).unwrap(), b"garbage");
        assert_eq!(sorted(&lib), vec!["A", "B"]);
        fs::remove_dir(&blocker).unwrap();
        if repair_by_add {
            lib.add(input("C", "c@x.test")).unwrap();
        } else {
            lib.refresh_if_changed().unwrap();
            assert_eq!(lib.take_notice(), Some(Notice::DataFileDamagedRestored));
        }
        let copies = damaged_copies(dir.path());
        assert_eq!(copies.len(), 1, "{copies:?}");
        assert_eq!(fs::read(dir.path().join(&copies[0])).unwrap(), b"garbage");
        let want: Vec<&str> = if repair_by_add {
            vec!["A", "B", "C"]
        } else {
            vec!["A", "B"]
        };
        drop(lib);
        assert_eq!(file_names(dir.path()), want);
    }

    #[test]
    fn no_backup_failed_repair_is_retried_by_the_next_refresh() {
        assert_no_backup_repair_retried(false);
    }

    #[test]
    fn no_backup_failed_repair_is_retried_by_the_next_add() {
        assert_no_backup_repair_retried(true);
    }

    fn assert_backup_lost_after_failed_repair_is_retried(repair_by_add: bool) {
        // N1: failed repair while the backup was valid, then the backup goes.
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        let m = dir.path().join(DATA_FILE);
        fs::write(&m, b"garbage").unwrap();
        let blocker = block_saves(dir.path());
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileDamaged));
        // The backup disappears while the folder is still blocked: the retry
        // fails again, leaving no copy, and memory is kept.
        fs::remove_file(dir.path().join(BACKUP_FILE)).unwrap();
        for _ in 0..3 {
            lib.refresh_if_changed().unwrap();
            assert!(lib.add(input("C", "c@x.test")).is_err());
        }
        assert_eq!(lib.take_notice(), None, "reported once");
        assert!(damaged_copies(dir.path()).is_empty());
        assert_eq!(fs::read(&m).unwrap(), b"garbage");
        assert_eq!(sorted(&lib), vec!["A", "B"]);
        // The folder is free again: the next refresh or add repairs.
        fs::remove_dir(&blocker).unwrap();
        if repair_by_add {
            lib.add(input("C", "c@x.test")).unwrap();
        } else {
            lib.refresh_if_changed().unwrap();
            assert_eq!(lib.take_notice(), Some(Notice::DataFileDamagedRestored));
        }
        let copies = damaged_copies(dir.path());
        assert_eq!(copies.len(), 1, "{copies:?}");
        assert_eq!(fs::read(dir.path().join(&copies[0])).unwrap(), b"garbage");
        let want: Vec<&str> = if repair_by_add {
            vec!["A", "B", "C"]
        } else {
            vec!["A", "B"]
        };
        drop(lib);
        assert_eq!(file_names(dir.path()), want);
    }

    #[test]
    fn backup_lost_after_failed_repair_is_retried_by_the_next_refresh() {
        assert_backup_lost_after_failed_repair_is_retried(false);
    }

    #[test]
    fn backup_lost_after_failed_repair_is_retried_by_the_next_add() {
        assert_backup_lost_after_failed_repair_is_retried(true);
    }

    #[test]
    fn backup_damaged_after_failed_repair_is_retried() {
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        fs::write(dir.path().join(DATA_FILE), b"garbage").unwrap();
        let blocker = block_saves(dir.path());
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileDamaged));
        fs::write(dir.path().join(BACKUP_FILE), b"also broken").unwrap();
        lib.refresh_if_changed().unwrap();
        assert!(damaged_copies(dir.path()).is_empty());
        fs::remove_dir(&blocker).unwrap();
        lib.refresh_if_changed().unwrap();
        assert_eq!(lib.take_notice(), Some(Notice::DataFileDamagedRestored));
        assert_eq!(damaged_copies(dir.path()).len(), 1);
        drop(lib);
        assert_eq!(file_names(dir.path()), vec!["A", "B"]);
    }

    #[test]
    fn refused_change_while_the_repair_fails_has_its_own_code() {
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_without_backup(dir.path());
        fs::write(dir.path().join(DATA_FILE), b"garbage").unwrap();
        let _blocker = block_saves(dir.path());
        let err = lib.add(input("C", "c@x.test")).err().unwrap();
        assert_eq!(err.code(), "data_file_repair_failed");
        assert!(!err.to_string().is_empty());
        assert_eq!(sorted(&lib), vec!["A", "B"]);
    }

    #[test]
    fn no_backup_failed_repair_still_exports_every_contact() {
        // T5 (core part): export works from memory in that state.
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        fs::create_dir(&src).unwrap();
        let mut lib = seed_without_backup(&src);
        fs::write(src.join(DATA_FILE), b"garbage").unwrap();
        let _blocker = block_saves(&src);
        lib.refresh_if_changed().unwrap();
        let to = dir.path().join("to");
        lib.export_to(&to).unwrap();
        assert_eq!(file_names(&to), vec!["A", "B"]);
    }

    #[test]
    fn newer_schema_main_is_never_moved_or_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let mut lib = seed_two(dir.path());
        let m = dir.path().join(DATA_FILE);
        let newer = br#"{"schema_version": 99, "contacts": [], "future": true}"#;
        fs::write(&m, newer).unwrap();
        let err = lib.refresh_if_changed().err().unwrap();
        assert_eq!(err.code(), "unsupported_version");
        assert_eq!(lib.take_notice(), None);
        assert_eq!(fs::read(&m).unwrap(), newer);
        assert!(damaged_copies(dir.path()).is_empty());
        assert_eq!(backup_names(dir.path()), vec!["A"]);
        assert_eq!(sorted(&lib), vec!["A", "B"]);
        assert!(lib.add(input("C", "c@x.test")).is_err());
        assert_eq!(fs::read(&m).unwrap(), newer);
    }

    #[test]
    fn corrupt_main_on_a_fresh_open_is_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        drop(seed_two(dir.path()));
        fs::write(dir.path().join(DATA_FILE), b"{ broken").unwrap();
        let (lib, notice) = open(dir.path());
        assert_eq!(notice, Some(Notice::RecoveredFromBackup));
        assert_eq!(names(&lib), vec!["A"]);
        assert_eq!(fs::read(dir.path().join(DATA_FILE)).unwrap(), b"{ broken");
        assert!(damaged_copies(dir.path()).is_empty());
    }

    /// Every file in `dir` with its bytes, sorted by name.
    fn snapshot(dir: &std::path::Path) -> Vec<(String, Vec<u8>)> {
        let mut v: Vec<(String, Vec<u8>)> = fs::read_dir(dir)
            .unwrap()
            .map(|e| {
                let e = e.unwrap();
                let bytes = fs::read(e.path()).unwrap_or_default();
                (e.file_name().to_string_lossy().into_owned(), bytes)
            })
            .collect();
        v.sort();
        v
    }

    #[test]
    fn export_with_a_damaged_main_writes_memory_not_the_backup() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        fs::create_dir(&src).unwrap();
        let lib = seed_two(&src);
        // Damaged main + good backup [A] on disk, memory [A,B] (the state
        // before R1's repair, or when it could not run).
        fs::write(src.join(DATA_FILE), b"{ broken").unwrap();
        let before = snapshot(&src);
        let to = dir.path().join("new").join("place");
        lib.export_to(&to).unwrap();
        assert_eq!(file_names(&to), vec!["A", "B"]);
        let (_, notice) = open(&to);
        assert_eq!(notice, None);
        assert_eq!(backup_names(&to), vec!["A", "B"], "a valid backup exists");
        assert_eq!(snapshot(&src), before, "source folder untouched");
    }

    #[test]
    fn export_with_a_missing_main_writes_everything() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        fs::create_dir(&src).unwrap();
        let lib = seed_two(&src);
        fs::remove_file(src.join(DATA_FILE)).unwrap();
        let before = snapshot(&src);
        let to = dir.path().join("to");
        lib.export_to(&to).unwrap();
        assert_eq!(file_names(&to), vec!["A", "B"]);
        assert_eq!(snapshot(&src), before);
    }

    #[test]
    fn export_refuses_a_target_that_has_data() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        fs::create_dir(&src).unwrap();
        let lib = seed_two(&src);
        for name in [DATA_FILE, BACKUP_FILE] {
            let to = dir.path().join(format!("to-{name}"));
            fs::create_dir(&to).unwrap();
            fs::write(to.join(name), b"precious").unwrap();
            let before = snapshot(&to);
            assert!(matches!(lib.export_to(&to), Err(CopyError::TargetHasData)));
            assert_eq!(snapshot(&to), before, "{name}");
        }
    }

    #[test]
    fn export_failure_leaves_no_partial_files_and_a_retry_works() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        fs::create_dir(&src).unwrap();
        let lib = seed_two(&src);
        let before = snapshot(&src);
        let to = dir.path().join("to");
        fs::create_dir(&to).unwrap();
        fs::write(to.join("notes.txt"), b"mine").unwrap();
        // The backup temp name is taken by a folder: the second save fails
        // after the first one wrote contacts.json.
        let blocker = to.join("contacts.json.bak.tmp");
        fs::create_dir(&blocker).unwrap();
        assert!(matches!(lib.export_to(&to), Err(CopyError::Io(_))));
        fs::remove_dir(&blocker).unwrap();
        assert_eq!(
            snapshot(&to),
            vec![("notes.txt".to_string(), b"mine".to_vec())],
            "only pre-existing files remain"
        );
        lib.export_to(&to).unwrap();
        assert_eq!(file_names(&to), vec!["A", "B"]);
        assert_eq!(fs::read(to.join("notes.txt")).unwrap(), b"mine");
        assert_eq!(snapshot(&src), before);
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
            (
                LibraryError::DamagedFileNotRepaired,
                "data_file_repair_failed",
            ),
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
            Notice::DataFileDamagedRestored,
        ] {
            assert_eq!(serde_json::to_value(n).unwrap(), n.code());
        }
        assert_eq!(
            Notice::DataFileDamagedRestored.code(),
            "data_file_damaged_restored"
        );
        assert_eq!(Notice::DataFileMissing.code(), "data_file_missing");
        assert_eq!(Notice::DataFileRestored.code(), "data_file_restored");
    }
}
