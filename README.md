# Contact Tray

Contact Tray is a small address book that lives in your Windows system tray. Press a keyboard shortcut, type a name, nickname, company or part of an email address, and see right away who that person is. If you copied an email address (for example from Outlook), it is filled into the search box for you, so you can add a new person in a few seconds. Your contacts are kept in a plain file in a folder you choose, so you can back it up or copy it to another computer. A synced folder (OneDrive, Dropbox) works, but do not use the app on two computers at the same time: the last save wins, and changes from the other computer can be lost (see "Backup and sharing a folder" in the user guide).

<!-- screenshot: search window — add after first Windows build -->

## Download

Get the installer from the [Releases page](https://github.com/sallmonz/contact-tray/releases):

- Windows: the `.exe` installer

Version 1.0.0 is published for Windows only. macOS installers are not published yet because they have not been tested. Developers can build the macOS app from source (see [docs/dev-setup.md](docs/dev-setup.md)), without any support promise.

The installer is not code-signed yet, so Windows will show a warning the first time. The user guide explains why and how to continue safely. Download only from the official Releases page above.

Each release also has a `SHA256SUMS.txt` file so you can check your download (see "Verify your download" in the user guide). To report a security problem, see [SECURITY.md](SECURITY.md).

## User guide

- [User guide (English)](docs/user-guide.md)
- [คู่มือการใช้งาน (ภาษาไทย)](docs/user-guide.th.md)

## Privacy

Your contacts stay on your computer, in the folder you choose. The app does not use the network and has no telemetry. Nothing is sent anywhere.

## Status / known limitations

- The author tests the app on Windows. There is no macOS installer in 1.0.0: the macOS build has not been tested by the author yet.
- The installer is unsigned (no Windows certificate), so expect a security warning on first launch.
- There are no automatic updates; download new versions manually from Releases.
- The data file is not encrypted. Use BitLocker (Windows) if you need that (FileVault on a macOS build you make yourself).
- Search shows at most 50 results, and the tray menu labels are English only.
- Version 1.0.0 is the first release: it has been tested by hand on Windows only, so please keep your own backup of the data folder (see the user guide).

## Testing a development build

Testers do not need to install any developer tools. After a change is pushed to `develop`, GitHub builds a Windows installer: open the Actions tab, choose the "Dev build" run, and download the artifact (a GitHub login is required). Dev builds are unsigned, expire after 14 days, and are **not official releases**; only the [Releases page](https://github.com/sallmonz/contact-tray/releases) is official. Step by step: [docs/dev-setup.md](docs/dev-setup.md) (Thai: [docs/dev-setup.th.md](docs/dev-setup.th.md)).

## For developers

Prerequisites: see [docs/dev-setup.md](docs/dev-setup.md) (Thai: [docs/dev-setup.th.md](docs/dev-setup.th.md)) and https://v2.tauri.app/start/prerequisites/ (Rust, Node.js, and the platform build tools).

```
npm ci                 # install JavaScript dependencies
npm run tauri dev      # run the app in development mode
npm run tauri build    # build the installer for your platform
cargo test --workspace # Rust tests
npm test               # TypeScript tests
```

Setup, common build errors and the difference between dev builds, local builds and releases are in the [developer setup guide](docs/dev-setup.md).

Repo layout:

- `core/` - Rust library: contact model, search, storage (atomic writes and backup), config
- `src-tauri/` - Tauri app shell: tray icon, global hotkey, window handling, commands
- `src/` - TypeScript user interface (views, translations in `src/i18n.ts`)
- `docs/` - user guides (English and Thai) and the manual Windows test checklist
- `.github/workflows/` - CI and the release workflow (builds draft releases from `v*` tags)
- `docs/release-checklist.md` - owner-only GitHub settings and the per-release routine
- `docs/release-runbook.md` - the ordered steps to publish a release
- `CHANGELOG.md` - what changed in each version

## License

MIT. See [LICENSE](LICENSE).
