# Security policy

Contact Tray stores people's contact details (names, email addresses, companies, notes). Please treat any security problem as serious, and report it privately.

## Reporting a vulnerability

Please do **not** open a public issue, pull request or discussion for a security problem.

Report it privately through GitHub:

1. Go to https://github.com/sallmonz/contact-tray/security
2. Click **Report a vulnerability**.
3. Describe the problem, how to reproduce it, and which version (release tag) you used.

Only the maintainer can see the report. You should get a first answer within 14 days. If the **Report a vulnerability** button is not there, private reporting has not been switched on yet; in that case open a public issue that only says you have a security report and asks for a private contact, without any details.

## Supported versions

Only the latest release on the [Releases page](https://github.com/sallmonz/contact-tray/releases) receives security fixes. Older versions will not be patched; please update.

## Scope

In scope:

- The app's handling of user data: reading, writing, backing up and copying `contacts.json` and the app's own `config.json`, and anything that could leak, corrupt or delete that data.
- The app's permissions: anything that lets the app window (web view) reach the network, run programs, or read or write files beyond what the app is meant to do.
- The build and release pipeline in this repository (`.github/workflows/`, dependency lockfiles, the release checksums): anything that could let someone other than the maintainer publish or alter a release.

Out of scope:

- Someone who already controls your user account or computer reading the data file. The file is not encrypted; use BitLocker (Windows), or FileVault on a macOS build you make yourself.
- Warnings from Windows SmartScreen (or macOS Gatekeeper on a macOS build you make yourself). The installer is not code-signed yet (known limitation). Version 1.0.0 is released for Windows only.
- Problems in Tauri, WebView2/WebKit, Rust crates or npm packages that do not affect this app. Please report those to the upstream project. If one does affect this app, a report here is welcome.

## Where official files come from

The only official downloads are the files attached to releases at:

https://github.com/sallmonz/contact-tray/releases

Every release includes `SHA256SUMS.txt`. Check your download against it before running it; the user guide explains how ("Verify your download" in [docs/user-guide.md](docs/user-guide.md), Thai: [docs/user-guide.th.md](docs/user-guide.th.md)). Files from any other website, chat message, email attachment or fork are not official, even if they have the same name.

The app has no automatic updater and never downloads anything by itself. If something claims to be a Contact Tray update, ignore it and go to the Releases page yourself.

### Development builds are not releases

The Actions tab also contains runs of a workflow called "Dev build". It builds a Windows installer from the `develop` branch so testers can try changes without installing developer tools. These files are development builds for testers, **not official releases**. They are unsigned, have no `SHA256SUMS.txt` attached to a release, and expire after 14 days. Only https://github.com/sallmonz/contact-tray/releases is official. See [docs/dev-setup.md](docs/dev-setup.md).
