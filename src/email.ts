/**
 * Same rules as `normalize_email` in core/src/model.rs: pull the address out of
 * `Name <addr>`, strip `mailto:`, trim, lowercase; reject anything without
 * exactly one `@`, with whitespace, or without a dotted domain.
 * Never throws (string methods only; no byte indexing).
 */
export function extractEmail(text: string): string | null {
  let s = text.trim();
  const start = s.lastIndexOf("<");
  const end = s.lastIndexOf(">");
  if (start !== -1 && end !== -1 && start < end) {
    s = s.slice(start + 1, end).trim();
  }
  if (s.slice(0, 7).toLowerCase() === "mailto:") {
    s = s.slice(7).trim();
  }
  s = s.toLowerCase();
  if (/\s/u.test(s)) return null;
  const parts = s.split("@");
  if (parts.length !== 2) return null;
  const [local, domain] = parts;
  if (local === "" || !domain.includes(".") || domain.startsWith(".") || domain.endsWith(".")) {
    return null;
  }
  return s;
}

/** Non-blank entries that are not valid emails (for flagging in the form). */
export function invalidEmails(entries: string[]): string[] {
  return entries.filter((e) => e.trim() !== "" && extractEmail(e) === null);
}
