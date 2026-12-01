use crate::model::{Book, Contact};
use unicode_normalization::UnicodeNormalization;

/// NFKC + lowercase, so Thai sara-am variants and letter case compare equal.
fn normalize(s: &str) -> String {
    s.nfkc().collect::<String>().to_lowercase()
}

/// Contact fields normalized once per search call.
struct Fields {
    name: String,
    nickname: String,
    emails: Vec<String>,
    company: String,
    title: String,
    notes: String,
}

impl Fields {
    fn new(c: &Contact) -> Self {
        Fields {
            name: normalize(&c.name),
            nickname: normalize(&c.nickname),
            emails: c.emails.iter().map(|e| normalize(e)).collect(),
            company: normalize(&c.company),
            title: normalize(&c.title),
            notes: normalize(&c.notes),
        }
    }

    /// Best (lowest) tier at which `term` matches, or `None`.
    /// 0 exact email, 1 nickname, 2 name, 3 partial email, 4 company/title, 5 notes.
    fn tier(&self, term: &str) -> Option<u8> {
        if self.emails.iter().any(|e| e == term) {
            Some(0)
        } else if self.nickname.contains(term) {
            Some(1)
        } else if self.name.contains(term) {
            Some(2)
        } else if self.emails.iter().any(|e| e.contains(term)) {
            Some(3)
        } else if self.company.contains(term) || self.title.contains(term) {
            Some(4)
        } else if self.notes.contains(term) {
            Some(5)
        } else {
            None
        }
    }
}

/// Case-insensitive, Thai-safe search. Every whitespace-separated term must
/// match some field; rank is the tier of the first term, ties go to the most
/// recently updated contact, then input order. An empty query returns all
/// contacts, most recently updated first.
pub fn search<'a>(book: &'a Book, query: &str, limit: usize) -> Vec<&'a Contact> {
    if limit == 0 {
        return Vec::new();
    }
    let terms: Vec<String> = query.split_whitespace().map(normalize).collect();
    let mut hits: Vec<(u8, &'a Contact)> = if terms.is_empty() {
        book.contacts.iter().map(|c| (0, c)).collect()
    } else {
        book.contacts
            .iter()
            .filter_map(|c| {
                let fields = Fields::new(c);
                let mut rank = None;
                for term in &terms {
                    let tier = fields.tier(term)?;
                    rank.get_or_insert(tier);
                }
                rank.map(|r| (r, c))
            })
            .collect()
    };
    // Stable sort keeps input order on full ties.
    hits.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| b.1.updated_at.cmp(&a.1.updated_at))
    });
    hits.into_iter().take(limit).map(|(_, c)| c).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contact(id: &str, updated: &str) -> Contact {
        Contact {
            id: id.into(),
            created_at: updated.into(),
            updated_at: updated.into(),
            ..Default::default()
        }
    }

    fn book(contacts: Vec<Contact>) -> Book {
        Book {
            contacts,
            ..Default::default()
        }
    }

    fn ids(found: &[&Contact]) -> Vec<String> {
        found.iter().map(|c| c.id.clone()).collect()
    }

    #[test]
    fn ranks_exact_email_then_nickname_then_name_then_company_then_notes() {
        let q = "somchai@acme.example";
        let mut by_notes = contact("notes", "2025-05-01T00:00:00Z");
        by_notes.notes = format!("wrote from {q}");
        let mut by_company = contact("company", "2025-04-01T00:00:00Z");
        by_company.company = format!("{q} Ltd");
        let mut by_name = contact("name", "2025-03-01T00:00:00Z");
        by_name.name = format!("สมชาย ใจดี ({q})");
        let mut by_nick = contact("nickname", "2025-02-01T00:00:00Z");
        by_nick.nickname = format!("ชาย {q}");
        let mut by_email = contact("email", "2025-01-01T00:00:00Z");
        by_email.emails = vec![q.into()];
        // Newest-first input order is the reverse of the expected rank, and
        // recency favours the lower tiers, so only ranking can explain it.
        let b = book(vec![by_notes, by_company, by_name, by_nick, by_email]);
        assert_eq!(
            ids(&search(&b, q, 10)),
            ["email", "nickname", "name", "company", "notes"]
        );
    }

    #[test]
    fn partial_email_sits_between_name_and_company_and_title_ties_company() {
        let mut by_title = contact("title", "2025-05-01T00:00:00Z");
        by_title.title = "acme".into();
        let mut by_company = contact("company", "2025-04-01T00:00:00Z");
        by_company.company = "ACME".into();
        let mut by_partial = contact("partial", "2025-03-01T00:00:00Z");
        by_partial.emails = vec!["somchai@acme.example".into()];
        let mut by_name = contact("name", "2025-02-01T00:00:00Z");
        by_name.name = "Acme Person".into();
        let b = book(vec![by_company, by_title, by_partial, by_name]);
        // company and title share a tier, so the newer one (title) goes first.
        assert_eq!(
            ids(&search(&b, "acme", 10)),
            ["name", "partial", "title", "company"]
        );
    }

    #[test]
    fn is_case_insensitive() {
        let mut c = contact("a", "2025-01-01T00:00:00Z");
        c.company = "ACME".into();
        let b = book(vec![c]);
        assert_eq!(search(&b, "acme", 10).len(), 1);
        assert_eq!(search(&b, "AcMe", 10).len(), 1);
    }

    #[test]
    fn matches_partial_email() {
        let mut c = contact("a", "2025-01-01T00:00:00Z");
        c.emails = vec!["somchai@acme.example".into()];
        let b = book(vec![c]);
        assert_eq!(search(&b, "somchai@ac", 10).len(), 1);
    }

    #[test]
    fn multiple_terms_must_all_match() {
        let mut c = contact("a", "2025-01-01T00:00:00Z");
        c.name = "สมชาย ใจดี".into();
        c.company = "ACME".into();
        let b = book(vec![c]);
        assert_eq!(search(&b, "ชาย acme", 10).len(), 1);
        assert!(search(&b, "ชาย globex", 10).is_empty());
    }

    #[test]
    fn thai_sara_am_variants_match() {
        let composed = "น\u{0E49}\u{0E33}";
        let decomposed = "น\u{0E49}\u{0E4D}\u{0E32}";
        assert_ne!(composed, decomposed);

        let mut c = contact("a", "2025-01-01T00:00:00Z");
        c.name = composed.into();
        let b = book(vec![c]);
        assert_eq!(search(&b, decomposed, 10).len(), 1);

        let mut c = contact("b", "2025-01-01T00:00:00Z");
        c.name = decomposed.into();
        let b = book(vec![c]);
        assert_eq!(search(&b, composed, 10).len(), 1);
    }

    #[test]
    fn empty_query_returns_most_recently_updated_first() {
        let b = book(vec![
            contact("old", "2025-01-01T00:00:00Z"),
            contact("new", "2025-03-01T00:00:00Z"),
            contact("mid", "2025-02-01T00:00:00Z"),
        ]);
        assert_eq!(ids(&search(&b, "", 10)), ["new", "mid", "old"]);
        assert_eq!(ids(&search(&b, "   ", 10)), ["new", "mid", "old"]);
        assert_eq!(ids(&search(&b, "", 2)), ["new", "mid"]);
        assert!(search(&b, "", 0).is_empty());
    }

    #[test]
    fn search_5000_contacts_is_fast() {
        let contacts = (0..5000)
            .map(|i| {
                let mut c = contact(&i.to_string(), "2025-01-01T00:00:00Z");
                c.name = format!("สมชาย ใจดี {i}");
                c.nickname = "ชาย".into();
                c.emails = vec![format!("user{i}@acme.example")];
                c.company = "ACME".into();
                c.notes = "fictional note about น\u{0E49}\u{0E33}".into();
                c
            })
            .collect();
        let b = book(contacts);
        let start = std::time::Instant::now();
        let found = search(&b, "ชาย acme", 50);
        let elapsed = start.elapsed();
        assert_eq!(found.len(), 50);
        assert!(elapsed.as_millis() < 250, "took {elapsed:?}");
    }
}
