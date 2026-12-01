# Release and repository security checklist (owner only)
ไทย: [release-checklist.th.md](release-checklist.th.md)

This page is for the repository owner (`sallmonz`). The code in this repository already does what code can do: minimal app permissions, an allowlist of direct dependencies plus a fixed CSP (checked in CI, see Part D), dependency audit in CI, pinned actions, read-only release builds, a draft release gated by the `release` environment, and `SHA256SUMS.txt` attached to every release.

**None of the GitHub settings below can be set from code.** Until you set them yourself, they are not in effect. GitHub renames menus from time to time; if a name below does not match exactly, look for the closest one, and the GitHub Docs search box usually finds it.

Part A is one-time setup. Part B is the routine for every release. Part C is what to do if something goes wrong. Part D lists what is still not covered.

---

## Part A: one-time setup on GitHub

### A1. Protect your GitHub account (most important)

The biggest risk is someone taking over your account: then every other protection on this page can be switched off by them.

1. Click your profile picture (top right) → **Settings** → **Password and authentication**.
2. Under **Passkeys**, click **Add a passkey** (uses your phone, Windows Hello or Touch ID). A hardware security key is just as good (**Security keys** under two-factor methods).
3. Under **Two-factor authentication**, click **Enable two-factor authentication** if it is not on yet. Prefer an authenticator app over SMS.
4. Download the **recovery codes** and keep them offline (printed, or in a password manager), not in this repository and not in your email.
5. While you are in Settings: check **Sessions**, **SSH and GPG keys**, **Developer settings → Personal access tokens** and **Applications** (authorized OAuth apps / GitHub Apps). Remove anything you do not recognize or no longer use.

- [ ] Passkey or security key added
- [ ] 2FA on, recovery codes stored offline
- [ ] Old tokens, keys and apps removed

### A2. Ruleset for the `main` branch

Goal: no direct pushes, every change goes through a pull request with green CI, no force-push, no deleting `main`.

1. Open the repository → **Settings** → **Rules** → **Rulesets**.
2. **New ruleset** → **New branch ruleset**.
3. **Ruleset name**: `main`. **Enforcement status**: **Active**.
4. **Bypass list**: see "If you work alone" below.
5. **Target branches** → **Add target** → **Include default branch**.
6. Tick these rules:
   - **Restrict deletions**
   - **Block force pushes**
   - **Require a pull request before merging**
     - **Required approvals**: see below.
     - **Dismiss stale pull request approvals when new commits are pushed**: on.
     - **Require review from Code Owners**: on (uses `.github/CODEOWNERS`), if you use approvals.
   - **Require status checks to pass** → **Add checks** and add each CI job:
     `audit (deps and plugin policy)`, `core`, `ui`, `app (windows-latest)`, `app (macos-latest)`, `app (ubuntu-latest)`.
     (A check only appears in the search box after it has run at least once, e.g. on a test pull request.)
7. Click **Create**.

**If you work alone (honest options).** GitHub does not let you approve your own pull request. So "at least 1 approving review" would block your own work. Pick one:

- **Option 1 (simplest, recommended while you are alone):** **Required approvals = 0**, leave the bypass list empty. You still must open a PR, CI must pass, and nobody can force-push or delete `main`. This stops accidental direct pushes and unchecked code, but does not give a second pair of eyes.
- **Option 2:** **Required approvals = 1** + **Require review from Code Owners**, and add the **Repository admin** role to the **Bypass list** with mode **For pull requests only**. Anyone else (for example a collaborator you add later) then needs your approval; you merge your own PRs by bypassing. Bypasses are logged.
- **Option 3 (strongest):** add a second trusted person's account as a collaborator, add them to `.github/CODEOWNERS`, and require **1** approval from Code Owners with an empty bypass list. Every change, including yours, is then reviewed by someone else.

- [ ] `main` ruleset active (option: ___ )
- [ ] Required status checks added and showing on a test PR

### A3. Ruleset for release tags `v*`

Goal: only you can create, move or delete version tags. A `v*` tag is what starts the release workflow.

1. **Settings** → **Rules** → **Rulesets** → **New ruleset** → **New tag ruleset**.
2. **Ruleset name**: `release tags`. **Enforcement status**: **Active**.
3. **Target tags** → **Add target** → **Include by pattern** → `v*`.
4. Tick **Restrict creations**, **Restrict updates**, **Restrict deletions**, **Block force pushes**.
5. **Bypass list** → **Add bypass** → **Repository admin** (you), mode **Always allow**. This makes you the only one who can create `v*` tags.
6. **Create**.

Check: the release workflow also refuses tags whose commit is not on `main` (job `preflight`), and the publish step uses `--verify-tag`, so the workflow never creates tags itself.

- [ ] Tag ruleset active, only Repository admin can bypass

### A4. Actions settings

**Settings** → **Actions** → **General**:

1. **Actions permissions**: choose **Allow sallmonz, and select non-sallmonz, actions and reusable workflows**, tick **Allow actions created by GitHub**, and in the allow list enter:
   `dtolnay/rust-toolchain@*, swatinem/rust-cache@*`
   (these are the only non-GitHub actions the workflows use; all are pinned to full commit SHAs in the workflow files). If your page shows **Require actions to be pinned to a full-length commit SHA**, tick it too.
2. **Fork pull request workflows from outside collaborators**: choose **Require approval for all outside collaborators** (newer UI may say "Require approval for all external contributors"). Before you click **Approve and run** on a fork PR, read its changes to `.github/`, `package.json`, `scripts/` and `build.rs` files.
3. **Workflow permissions**: choose **Read repository contents and packages permissions** (read-only default). The release workflow asks for write access only in its `publish` job.
4. Untick **Allow GitHub Actions to create and approve pull requests**.
5. **Save** each section.

- [ ] Allowed actions limited
- [ ] Fork PR approval required for outside collaborators
- [ ] Default token read-only; Actions cannot create/approve PRs

### A5. Environment `release`

**Do this BEFORE you push any `v*` tag.** If the `release` environment does not exist yet, GitHub creates it automatically, *without any protection*, the first time a workflow uses it; the `publish` job would then run without waiting for your approval.

The `publish` job (the only job with write access, which creates the draft release) waits for your approval.

1. **Settings** → **Environments** → **New environment** → name `release` → **Configure environment**.
2. Tick **Required reviewers** and add yourself (`sallmonz`).
   - Leave **Prevent self-review** OFF while you work alone: you push the tag yourself, and with it on you could not approve your own run.
3. **Deployment branches and tags** → **Selected branches and tags** → **Add deployment branch or tag rule** → **Ref type: Tag** → pattern `v*` → **Add rule**.
4. Do not add any environment secrets. The workflow needs none.
5. **Save protection rules**.

- [ ] Environment `release` with you as required reviewer, tags `v*` only

### A6. Security features

**Settings** → **Advanced Security** (on older pages: **Code security** or **Code security and analysis**):

1. **Dependency graph**: Enable (usually already on for public repositories).
2. **Dependabot alerts**: Enable.
3. **Dependabot security updates**: Enable. (Version updates are configured by `.github/dependabot.yml`; review those PRs like any other change; Dependabot cannot merge anything by itself.)
4. **Secret Protection / Secret scanning**: Enable, and enable **Push protection**.
5. **Private vulnerability reporting**: Enable. `SECURITY.md` tells people to use it.

Also, if available: **Settings** → **General** → **Releases** → **Enable release immutability**. Published releases (their assets and tag) then cannot be changed afterwards. Drafts can still be edited, so the checks in Part B still matter.

- [ ] Dependabot alerts + security updates on
- [ ] Secret scanning + push protection on
- [ ] Private vulnerability reporting on
- [ ] Release immutability on (if offered)

### A7. Collaborators and integrations

**Settings** → **Collaborators**: keep the list as short as possible. **Settings** → **Deploy keys**, **Webhooks**, **GitHub Apps** (under **Integrations**): remove anything you did not add on purpose.

- [ ] Reviewed

---

## Part B: every release

Do this for every version, before you click **Publish release**.

1. **Prepare.** On `main` with green CI: set the same version in `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `package.json` (via a PR). The release job refuses installers whose file name does not contain the tag's version.
2. **Tag** the merged commit on `main` and push only that tag. First make sure the `release` environment exists and has you as required reviewer (A5): create and protect it BEFORE pushing any `v*` tag, otherwise GitHub creates it unprotected on first use and the publish job runs without approval.
   ```
   git switch main && git pull
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```
3. **Check the run.** **Actions** → **Release** → the new run:
   - [ ] Event is `push`, branch/tag is `vX.Y.Z`, and the actor is you. If you did not push this tag, stop and go to Part C.
   - [ ] `preflight` and the single `build` job (`build (windows-x64)`) are green. (macOS is not built in 1.0.0.)
4. **Approve.** `publish` waits for you: **Review deployments** → tick `release` → **Approve and deploy**. Only approve runs you started.
   - [ ] The `publish` job showed **Waiting for review** before it ran. If it did not wait, stop: the environment is unprotected. Delete the draft it created, fix A5, then start again.
5. **Check the draft.** **Releases** → the draft `Contact Tray vX.Y.Z`:
   - [ ] Exactly 2 files: `Contact-Tray_X.Y.Z_x64-setup.exe` and `SHA256SUMS.txt`. Nothing else (GitHub's automatic "Source code" archives are not ours), and no second draft for the same tag.
   - [ ] `SHA256SUMS.txt` on the draft matches the checksums printed in the `publish` job log (step "Check installers and write SHA256SUMS.txt").
   - [ ] Download both files and check them (in the download folder):
     - Git Bash / Linux: `sha256sum -c SHA256SUMS.txt`
     - macOS (only if you ever publish macOS files): `shasum -a 256 -c SHA256SUMS.txt`
     - Windows PowerShell: `Get-FileHash .\<file> -Algorithm SHA256` for each file and compare by eye.
6. **Read what changed since the last release:**
   ```
   git fetch --tags
   git log --oneline vPREV..vX.Y.Z
   git diff --stat vPREV..vX.Y.Z
   ```
   - [ ] Every commit is one you know.
   - [ ] Look closely at any change under `.github/`, `src-tauri/` (especially `tauri.conf.json` and `capabilities/`), `scripts/`, `Cargo.lock`, `package-lock.json`, `Cargo.toml`, `package.json`.
7. **Test** the Windows installer with [manual-test.md](manual-test.md) on a real Windows machine.
   - [ ] Manual test passed
8. **Publish**: edit the draft → **Publish release**.

---

## Part C: if something goes wrong

If a release you did not intend is published, or a published release may contain malicious code:

1. **Stop the spread:** open the release → **Delete** (or, if immutable releases are on and it cannot be deleted, edit the title/notes to say "DO NOT USE" if possible). Delete the tag: `git push origin :refs/tags/vX.Y.Z` (and in **Tags** on GitHub).
2. **Secure the account:** change your GitHub password, sign out other **Sessions**, check 2FA and passkeys, revoke all **Personal access tokens**, SSH keys, OAuth apps and GitHub Apps you do not recognize. Check **Settings** → **Collaborators**, **Deploy keys**, **Webhooks**, **Rules**, **Environments**, **Actions** settings for changes you did not make (**Settings** → **Security log** on your account shows recent activity).
3. **Find the cause:** look at the Actions run that built it (who triggered it, which commit), and `git log` for commits you do not recognize. Revert them via a reviewed PR.
4. **Tell users:** publish a security advisory (**Security** → **Advisories** → **New draft security advisory**) and an issue/README notice: which version, what to do (uninstall, keep or restore their `contacts.json` from a backup made before installing that version, install the fixed version).
5. **Release a fixed version** with a new version number, following Part B in full.

---

## Part D: what this protects against, and what it does not

| Protects against | Does NOT protect against |
| --- | --- |
| A pull request from a stranger being merged by mistake without CI (with A2) | Someone who takes over your GitHub account (all settings can be changed back). 2FA with a passkey (A1) is the defence. |
| A fork PR's workflow getting write access or secrets (fork PRs get a read-only token; no `pull_request_target`; approval needed, A4) | A malicious dependency update that you review and merge (Dependabot and audits only catch *known* problems) |
| A `v*` tag pushed by someone else starting a release (A3; plus `preflight` refuses commits not on `main`) | A GitHub Action that was already bad at the commit you pinned, or that you update to a bad commit |
| A release going public without you (drafts only; `publish` needs your approval, A5; you click Publish) | A collaborator with write access changing workflow files on a branch (only partly mitigated by A2/A3; keep collaborators to a minimum) |
| Build steps (npm install scripts, cargo build scripts) abusing a write token: release builds only have read access and no caches | GitHub itself, or the Rust/Node toolchains, being compromised |
| Corrupted or swapped downloads (`SHA256SUMS.txt`) | Someone who can change the Releases page changing both the files and `SHA256SUMS.txt` |
| A new dependency (for example an HTTP client such as `reqwest`, or a network/shell/opener Tauri plugin) slipping in unnoticed: CI fails unless the dependency is also added to `scripts/allowed-dependencies.txt` (owner-reviewed via CODEOWNERS). CI also fails on a changed CSP, shell/http/fs/updater or remote-URL permissions, and Tauri config overlays | Malicious code that uses only already-allowed dependencies or the Rust standard library (for example `std::net` to send `contacts.json` somewhere), or a malicious new *version* of an allowed crate. CI cannot see intent: read every Rust/TypeScript diff |
| | A user downloading from somewhere other than the official Releases page |

### Development builds are not releases

The workflow `.github/workflows/dev-build.yml` ("Dev build", Actions tab) builds an unsigned Windows installer from pushes to `develop` (or a manual run) for testers. It uses a read-only token and no secrets, and it is not started by pull requests. Its artifacts are development builds, **not official releases**: they are unsigned, expire after 14 days, and are not published anywhere. Only https://github.com/sallmonz/contact-tray/releases is official; never point users to a Dev build artifact. Instructions for testers: [dev-setup.md](dev-setup.md).

### About the CI policy check

`scripts/check-app-policy.py` (CI job `audit`) fails when:

- a direct dependency in `Cargo.toml`, `core/Cargo.toml`, `src-tauri/Cargo.toml` (all dependency tables, including dev/build and target-specific ones) or `package.json` is not listed in `scripts/allowed-dependencies.txt`, or a crate is pulled from git/another registry or via `[patch]`/`[replace]`;
- the CSP in `src-tauri/tauri.conf.json` is not exactly the expected value written in the script;
- a capability grants `shell:`, `http:`, `fs:` or `updater:` permissions or IPC for remote URLs;
- a Tauri config overlay (`tauri.<platform>.conf.json`, `tauri.conf.json5`, `Tauri.toml`) or `src-tauri/permissions/` exists.

Adding a dependency is done by editing the allowlist in the same pull request; because `scripts/` is in CODEOWNERS, that change needs your review. Treat any new crate or package that can use the network as a security decision.

What it does **not** catch: indirect (transitive) dependencies, a malicious release of an allowed crate (only `cargo audit`/Dependabot for *known* issues, and lockfile review), and malicious code written with allowed crates or the standard library (e.g. `std::net::TcpStream`). Reviewing Rust and TypeScript diffs remains essential.

### Not done yet (known gaps)

- **No code signing.** Installers are not signed with a Windows (Authenticode) or Apple Developer ID certificate and are not notarized, so users see a Windows SmartScreen warning (and a Gatekeeper warning on any macOS build) and the OS cannot confirm who built the file. Next step when wanted: buy certificates and add signing to the release workflow (needs secrets stored in the `release` environment).
- **No encryption of the data file inside the app.** `contacts.json` is plain text; users are told to use BitLocker/FileVault.
- **No reproducible builds and no build provenance attestation.** Users cannot independently rebuild a byte-identical installer. A possible next step is GitHub artifact attestations (`actions/attest-build-provenance`), which lets users run `gh attestation verify`.
- **CSP still allows inline styles** (`style-src 'self' 'unsafe-inline'` in `src-tauri/tauri.conf.json`). Why it remains: the production build has no inline `<style>` or `style=` attributes and the TypeScript never sets inline style attributes (only CSS classes), so it can probably be removed. But the Vite dev server injects `<style>` tags, which would break `npm run tauri dev`, and the GUI could not be tested when this was written. Inline styles cannot run scripts; `script-src` stays `'self'` only. **Re-evaluate after manual testing:** remove `'unsafe-inline'`, run the full [manual-test.md](manual-test.md) on Windows, and keep the change only if every screen still looks right.
- **Known dev-tool advisories.** At the time of writing, `npm audit` (including dev dependencies) reports critical/moderate advisories in `vitest` and its `tinypool` / `@vitest/mocker` dependencies (test tools only, not shipped in the app). CI checks shipped packages only (`--omit=dev`). Fix by upgrading `vitest` to a fixed major version in a separate, reviewed PR.
- **Unmaintained Rust crates (warnings only).** `cargo audit` warns about `chrono` (unmaintained, used by `core`), and the Linux-only GTK stack (`glib`, `proc-macro-error`), which is not part of the Windows/macOS installers.
