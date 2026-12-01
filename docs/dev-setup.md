# Developer setup and test builds

ไทย: [dev-setup.th.md](dev-setup.th.md)

This page explains how to get a test build of Contact Tray, and how to set up a computer to build it. Windows is the main target. Releases are separate: see [Which build do I use?](#which-build-do-i-use).

## Who needs what

| You are | What you need |
| --- | --- |
| Tester (you only want to try the app) | Nothing to install except the app itself. Download a dev build, see the next section. |
| Contributor who only changes the TypeScript UI | Node.js 22, for `npm ci`, `npm test` and `npm run build`. You can run the tests and the type-check. You cannot open the app window without the Rust toolchain, because the window is the Tauri app. |
| Contributor who changes Rust, or wants to run or build the app locally | Node.js 22, Rust via rustup with the MSVC toolchain, Microsoft C++ Build Tools with the "Desktop development with C++" workload, and WebView2. |

MinGW (the GNU toolchain) is not supported by Tauri; see the prerequisites page: https://v2.tauri.app/start/prerequisites/

## Get a test build without installing any developer tools

A GitHub workflow called "Dev build" builds the Windows installer for you. This is a development build, not a release.

1. Push or merge your change to the `develop` branch. Or open the repository on GitHub, go to the Actions tab, choose "Dev build", click Run workflow and pick the branch `develop`.
2. Wait for the run to finish. It usually takes about 10 to 20 minutes (an estimate, not measured).
3. Open the run and scroll down to "Artifacts". Download the zip named `contact-tray-dev-windows-x64-<commit>`. You must be logged in to GitHub to download artifacts.
4. Extract the zip and run the `...-setup.exe` file inside.
5. Windows SmartScreen will warn you, because the build is not code-signed. Click "More info", then "Run anyway".
6. Optional check: open the run's summary page, copy the SHA-256 shown there, and compare it with the output of this command in PowerShell (in the folder with the file):
   ```
   Get-FileHash .\<file>-setup.exe -Algorithm SHA256
   ```
7. The artifact expires after 14 days. Run the workflow again to get a new one.
8. To test, continue with [manual-test.md](manual-test.md) (Thai: [manual-test.th.md](manual-test.th.md)). Start by removing the folder `%APPDATA%\io.github.sallmonz.contact-tray` so the first run is clean.

A dev build is not a release. It is unsigned and expires. The only official downloads are at https://github.com/sallmonz/contact-tray/releases

## Set up to build locally (Rust contributors)

One-time setup on Windows:

1. Install Git.
2. Install Node.js 22.
3. Install Rust with rustup from https://rustup.rs and keep the default MSVC toolchain.
4. Install the Microsoft C++ Build Tools. With winget:
   ```
   winget install --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
   Not verified by the author. If it fails, check the exact package id with `winget search BuildTools` and the Microsoft documentation. Manual alternative: download from https://visualstudio.microsoft.com/visual-cpp-build-tools/ and tick "Desktop development with C++".
5. Make sure WebView2 is installed (see https://v2.tauri.app/start/prerequisites/).
6. Close the terminal and open a new one, so the new tools are in PATH.
7. Check the tools:
   ```
   cargo --version
   rustc --version
   ```

Then, in the repository folder:

```
npm ci
npm run tauri dev
npm run tauri build -- --bundles nsis
```

- `npm run tauri dev` runs the app in development mode.
- `npm run tauri build -- --bundles nsis` builds the installer. It is written to `target\release\bundle\nsis\`.
- The first compile takes several minutes. Later builds are faster.

Common errors:

| Error | Fix |
| --- | --- |
| `cargo metadata ... program not found` | Rust is not in PATH. Close the terminal and open a new one. |
| `link.exe not found` | Install the C++ Build Tools with the "Desktop development with C++" workload. |
| "version mismatched Tauri packages" | The npm `@tauri-apps/*` packages and the `tauri` crate must have the same major.minor version. See the pins in `package.json`. |

## Which build do I use?

| Build | Who it is for | Notes |
| --- | --- | --- |
| Dev build artifact (Actions tab, "Dev build") | Testers | Unsigned. Expires after 14 days. Not a release. |
| Local build (`npm run tauri build`) | Contributors | Built on your own computer. Unsigned. Not a release. |
| Release (tag `v*`) | Everyone | Created as a draft, needs owner approval, includes checksums. The only official downloads. |
| `npm run tauri dev` | Development only | Runs the app with the dev server. Not an installer. |

**macOS:** version 1.0.0 has no official macOS installer, because the macOS build has not been tested. Contributors can build it from source on a Mac (`npm run tauri -- build --bundles dmg`). The result is unsigned, untested by the author and not a release. The release workflow builds Windows only; see the comment above the build matrix in `.github/workflows/release.yml` for how it can be re-enabled later.
