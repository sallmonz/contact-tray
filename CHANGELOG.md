# Changelog

All notable changes to Contact Tray are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [1.0.0] - Unreleased

First release.

### Added

- A small address book in the Windows system tray (the code also supports the macOS menu bar, which is untested). A global
  keyboard shortcut (changeable in Settings) or a click on the tray icon shows
  and hides the window.
- Search while you type across name, nickname, email, company, job title and
  notes, with several words all required to match and results ranked by how well
  they match.
- Add, edit and delete contacts (name, nickname, several emails, company, job
  title, notes). An email address belongs to one contact only. Deleting asks for
  confirmation.
- Optional prefill of the search box from an email address on the clipboard,
  so a copied Outlook address can be searched or added quickly.
- A data folder that you choose on first run. The contacts live in a plain
  `contacts.json` file there, which you can back up or copy to another computer
  and open with "Use an existing folder I copied".
- Protection against data loss: every save is atomic (write a new file, then
  replace); the previous version is kept as `contacts.json.bak`; a damaged data
  file is restored from the backup, and a data file that is damaged, removed or
  replaced while the app runs is repaired from memory without losing contacts
  (the damaged copy is kept beside it); a data file written by a newer app is
  never overwritten; only one copy of the app runs at a time (starting it again
  shows the window); and the chosen folder is checked (missing, not writable,
  inside the app's own folder, unreadable).
- Settings for the shortcut, clipboard prefill, start at login, language
  (Thai or English, following the system by default) and data folder.
- Keyboard shortcuts:
  - Search: Up/Down choose, Enter opens (or adds when nothing is found), Esc hides.
  - Contact card: Backspace or Esc goes back; Del asks to delete; then Enter or
    Del deletes and Backspace or Esc cancels. A held key does not delete.
  - Add/edit form: Enter saves (also in Notes), Shift+Enter is a new line in
    Notes, Esc cancels, Backspace cancels only when the cursor is not in a text
    field and the form is unchanged. Enter on a button presses that button.
  - Contact card and form keys are ignored while an input method (for example a
    Japanese, Chinese or Korean one) is composing text, while Ctrl, Alt or Cmd is
    held, and (Esc, Backspace, Del) when the key is held down and repeating.
- The contact card shows every field in the same layout as the edit form, with
  "—" for empty values, and the add/edit and contact screens keep clear space
  under their buttons.
- User guide in English and Thai, a manual test checklist for Windows, and an
  owner's release checklist and runbook.

### Security and build

- The app makes no network connections and has no telemetry; its permissions
  are kept to the minimum it needs, with a strict content security policy.
- CI checks the dependency allowlist, the security policy files and known
  advisories. GitHub Actions are pinned to full commit SHAs.
- Release installers are built with a read-only token. The release is created
  as a draft only after the owner approves the `release` environment, and the
  owner publishes it by hand. Each release carries `SHA256SUMS.txt`.

### Known limitations

- Version 1.0.0 is published as a Windows installer only. macOS installers are
  not published in 1.0.0 because the author has not tested them; macOS can be
  built from source (see `docs/dev-setup.md`) and may be released later.
- The author tests on Windows only.
- The installer is not code-signed, so Windows SmartScreen shows a warning on
  first launch.
- There are no automatic updates; download new versions from the Releases page.
- The data file is not encrypted. Use BitLocker or FileVault if you need that.
- Search shows at most 50 results.
- The tray menu labels are English only.
- Do not use the same data folder from two computers at the same time: the
  last save wins.

[1.0.0]: https://github.com/sallmonz/contact-tray/releases/tag/v1.0.0
