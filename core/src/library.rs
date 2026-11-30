use crate::model::{AddOutcome, Book, BookError, Contact, ContactInput};
use crate::search::search;
use crate::storage::{self, LoadOutcome, StorageError, DATA_FILE};
use serde::Serialize;
use std::fmt;
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Notice {
    RecoveredFromBackup,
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

pub struct Library {
    dir: PathBuf,
    book: Book,
    last_fp: Fingerprint,
}

/// Load the book from `dir`; maps storage failures to library errors.
fn load_book(dir: &std::path::Path) -> Result<(Book, Option<Notice>), LibraryError> {
    if !dir.is_dir() {
        return Err(LibraryError::DataDirMissing);
    }
    match storage::load(dir) {
        Ok(LoadOutcome::Fresh(b) | LoadOutcome::Loaded(b)) => Ok((b, None)),
        Ok(LoadOutcome::RecoveredFromBackup(b)) => Ok((b, Some(Notice::RecoveredFromBackup))),
        Err(StorageError::Corrupt) => Err(LibraryError::Corrupt),
        Err(e) => Err(e.into()),
    }
}

impl Library {
    pub fn open(dir: PathBuf) -> Result<(Library, Option<Notice>), LibraryError> {
        let fp = fingerprint(&dir);
        let (book, notice) = load_book(&dir)?;
        Ok((
            Library {
                dir,
                book,
                last_fp: fp,
            },
            notice,
        ))
    }

    /// Reload from disk if the data file changed since we last saw it. On
    /// any error the in-memory book is left as it was.
    pub fn refresh_if_changed(&mut self) -> Result<(), LibraryError> {
        if !self.dir.is_dir() {
            return Err(LibraryError::DataDirMissing);
        }
        let fp = fingerprint(&self.dir);
        if fp == self.last_fp {
            return Ok(());
        }
        let (book, _) = load_book(&self.dir)?;
        self.book = book;
        self.last_fp = fp;
        Ok(())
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
        let v = serde_json::to_value(Notice::RecoveredFromBackup).unwrap();
        assert_eq!(v, "recovered_from_backup");
    }
}
