use serde::{Deserialize, Serialize};
use std::fmt;

pub const SCHEMA_VERSION: u32 = 1;

/// One person in the address book, as stored in `contacts.json`.
///
/// Adding a field requires bumping `SCHEMA_VERSION` and writing a migration:
/// an older app reading a newer file would silently drop the unknown field
/// the next time it saves (serde ignores unknown fields), losing that data.
/// The version bump makes older apps refuse the file instead.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Contact {
    pub id: String,
    pub name: String,
    pub nickname: String,
    pub emails: Vec<String>,
    pub company: String,
    pub title: String,
    pub notes: String,
    /// RFC3339, UTC.
    pub created_at: String,
    /// RFC3339, UTC.
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct ContactInput {
    pub name: String,
    pub nickname: String,
    pub emails: Vec<String>,
    pub company: String,
    pub title: String,
    pub notes: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Book {
    pub schema_version: u32,
    pub contacts: Vec<Contact>,
}

impl Default for Book {
    fn default() -> Self {
        Book {
            schema_version: SCHEMA_VERSION,
            contacts: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "contact", rename_all = "snake_case")]
pub enum AddOutcome {
    Added(Contact),
    Existing(Contact),
}

#[derive(Clone, Debug, PartialEq)]
pub enum BookError {
    Empty,
    NotFound(String),
    EmailTakenBy(String),
}

impl fmt::Display for BookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BookError::Empty => write!(f, "contact needs a name, nickname or email"),
            BookError::NotFound(id) => write!(f, "contact not found: {id}"),
            BookError::EmailTakenBy(id) => write!(f, "email already used by contact {id}"),
        }
    }
}

impl std::error::Error for BookError {}

/// Extract a normalized (lowercase) email from loose input such as
/// `"Name <a@b.example>"` or `"mailto:a@b.example"`. Returns `None` if invalid.
pub fn normalize_email(raw: &str) -> Option<String> {
    let mut s = raw.trim();
    if let (Some(start), Some(end)) = (s.rfind('<'), s.rfind('>')) {
        if start < end {
            s = s[start + 1..end].trim();
        }
    }
    if s.get(..7)
        .is_some_and(|p| p.eq_ignore_ascii_case("mailto:"))
    {
        s = s[7..].trim();
    }
    let s = s.to_lowercase();
    if s.chars().any(char::is_whitespace) || s.matches('@').count() != 1 {
        return None;
    }
    let (local, domain) = s.split_once('@')?;
    if local.is_empty() || !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.')
    {
        return None;
    }
    Some(s)
}

fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}

/// Normalize, drop invalid and de-duplicate emails, preserving order.
fn clean_emails(raw: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for e in raw.iter().filter_map(|e| normalize_email(e)) {
        if !out.contains(&e) {
            out.push(e);
        }
    }
    out
}

fn is_empty(input: &ContactInput, emails: &[String]) -> bool {
    input.name.trim().is_empty() && input.nickname.trim().is_empty() && emails.is_empty()
}

fn apply(contact: &mut Contact, input: ContactInput, emails: Vec<String>) {
    contact.name = input.name.trim().to_string();
    contact.nickname = input.nickname.trim().to_string();
    contact.emails = emails;
    contact.company = input.company.trim().to_string();
    contact.title = input.title.trim().to_string();
    contact.notes = input.notes;
}

impl Book {
    pub fn add(&mut self, input: ContactInput) -> Result<AddOutcome, BookError> {
        let emails = clean_emails(&input.emails);
        if is_empty(&input, &emails) {
            return Err(BookError::Empty);
        }
        if let Some(existing) = emails.iter().find_map(|e| self.find_by_email(e)) {
            return Ok(AddOutcome::Existing(existing.clone()));
        }
        let stamp = now();
        let mut contact = Contact {
            id: uuid::Uuid::new_v4().to_string(),
            created_at: stamp.clone(),
            updated_at: stamp,
            ..Default::default()
        };
        apply(&mut contact, input, emails);
        self.contacts.push(contact.clone());
        Ok(AddOutcome::Added(contact))
    }

    pub fn update(&mut self, id: &str, input: ContactInput) -> Result<Contact, BookError> {
        let idx = self
            .contacts
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| BookError::NotFound(id.to_string()))?;
        let emails = clean_emails(&input.emails);
        if is_empty(&input, &emails) {
            return Err(BookError::Empty);
        }
        if let Some(other) = emails
            .iter()
            .filter_map(|e| self.find_by_email(e))
            .find(|c| c.id != id)
        {
            return Err(BookError::EmailTakenBy(other.id.clone()));
        }
        let contact = &mut self.contacts[idx];
        apply(contact, input, emails);
        contact.updated_at = now();
        Ok(contact.clone())
    }

    pub fn delete(&mut self, id: &str) -> Result<(), BookError> {
        let idx = self
            .contacts
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| BookError::NotFound(id.to_string()))?;
        self.contacts.remove(idx);
        Ok(())
    }

    pub fn find_by_email(&self, email: &str) -> Option<&Contact> {
        let wanted = normalize_email(email)?;
        self.contacts.iter().find(|c| c.emails.contains(&wanted))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(name: &str, emails: &[&str]) -> ContactInput {
        ContactInput {
            name: name.into(),
            emails: emails.iter().map(|e| e.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn normalize_email_cases() {
        assert_eq!(
            normalize_email("  Foo@BLA.example "),
            Some("foo@bla.example".into())
        );
        assert_eq!(
            normalize_email("mailto:foo@bla.example"),
            Some("foo@bla.example".into())
        );
        assert_eq!(
            normalize_email("Somchai Jaidee <Somchai@ACME.example>"),
            Some("somchai@acme.example".into())
        );
        assert_eq!(normalize_email("not an email"), None);
        assert_eq!(normalize_email(""), None);
    }

    #[test]
    fn normalize_email_non_ascii_does_not_panic() {
        assert_eq!(normalize_email("สมชาย"), None);
        assert_eq!(
            normalize_email("สมชาย ใจดี <Somchai@ACME.example>"),
            Some("somchai@acme.example".into())
        );
        assert_eq!(
            normalize_email("MAILTO:Foo@Bla.example"),
            Some("foo@bla.example".into())
        );
        assert_eq!(normalize_email("é<"), None);
        assert_eq!(normalize_email(">สม<"), None);
    }

    #[test]
    fn add_normalizes_and_stores_emails() {
        let mut book = Book::default();
        match book.add(input("A", &[" A@X.example "])).unwrap() {
            AddOutcome::Added(c) => {
                assert_eq!(c.emails, vec!["a@x.example".to_string()]);
                assert!(!c.id.is_empty());
                assert_eq!(c.created_at, c.updated_at);
            }
            other => panic!("expected Added, got {other:?}"),
        }
    }

    #[test]
    fn add_duplicate_email_returns_existing() {
        let mut book = Book::default();
        let first = match book.add(input("A", &["a@x.example"])).unwrap() {
            AddOutcome::Added(c) => c,
            other => panic!("expected Added, got {other:?}"),
        };
        match book.add(input("B", &["A@X.EXAMPLE"])).unwrap() {
            AddOutcome::Existing(c) => assert_eq!(c.id, first.id),
            other => panic!("expected Existing, got {other:?}"),
        }
        assert_eq!(book.contacts.len(), 1);
    }

    #[test]
    fn add_rejects_empty_input() {
        let mut book = Book::default();
        assert_eq!(book.add(ContactInput::default()), Err(BookError::Empty));
        assert_eq!(
            book.add(input("  ", &["not an email"])),
            Err(BookError::Empty)
        );
    }

    #[test]
    fn update_changes_fields_and_timestamp() {
        let mut book = Book::default();
        let AddOutcome::Added(c) = book.add(input("A", &["a@x.example"])).unwrap() else {
            panic!("expected Added")
        };
        std::thread::sleep(std::time::Duration::from_millis(5));
        let mut next = input("Alice", &["a2@x.example"]);
        next.company = "Acme".into();
        let u = book.update(&c.id, next).unwrap();
        assert_eq!(u.id, c.id);
        assert_eq!(u.name, "Alice");
        assert_eq!(u.company, "Acme");
        assert_eq!(u.emails, vec!["a2@x.example".to_string()]);
        assert_eq!(u.created_at, c.created_at);
        assert_ne!(u.updated_at, c.updated_at);
        assert_eq!(book.contacts[0], u);
    }

    #[test]
    fn update_rejects_email_of_other_contact() {
        let mut book = Book::default();
        let AddOutcome::Added(a) = book.add(input("A", &["a@x.example"])).unwrap() else {
            panic!("expected Added")
        };
        let AddOutcome::Added(b) = book.add(input("B", &["b@x.example"])).unwrap() else {
            panic!("expected Added")
        };
        assert_eq!(
            book.update(&b.id, input("B", &["A@x.example"])),
            Err(BookError::EmailTakenBy(a.id))
        );
    }

    #[test]
    fn update_unknown_id_and_empty() {
        let mut book = Book::default();
        assert_eq!(
            book.update("nope", input("A", &[])),
            Err(BookError::NotFound("nope".into()))
        );
        let AddOutcome::Added(a) = book.add(input("A", &[])).unwrap() else {
            panic!("expected Added")
        };
        assert_eq!(
            book.update(&a.id, ContactInput::default()),
            Err(BookError::Empty)
        );
    }

    #[test]
    fn delete_unknown_id() {
        let mut book = Book::default();
        assert_eq!(book.delete("nope"), Err(BookError::NotFound("nope".into())));
    }

    #[test]
    fn delete_removes_contact() {
        let mut book = Book::default();
        let AddOutcome::Added(a) = book.add(input("A", &["a@x.example"])).unwrap() else {
            panic!("expected Added")
        };
        book.delete(&a.id).unwrap();
        assert!(book.contacts.is_empty());
        assert!(book.find_by_email("a@x.example").is_none());
    }

    #[test]
    fn add_outcome_json_shape() {
        let mut book = Book::default();
        let outcome = book.add(input("A", &["a@x.example"])).unwrap();
        let v = serde_json::to_value(&outcome).unwrap();
        assert_eq!(v["kind"], "added");
        assert!(v["contact"]["id"].is_string());
        let existing = serde_json::to_value(AddOutcome::Existing(Contact::default())).unwrap();
        assert_eq!(existing["kind"], "existing");
    }

    #[test]
    fn book_default_has_schema_version() {
        assert_eq!(Book::default().schema_version, SCHEMA_VERSION);
    }
}
