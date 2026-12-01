# Release runbook: publishing v1.0.0 (owner only)
ไทย: [release-runbook.th.md](release-runbook.th.md)

This is the ordered list of what **you** (the repository owner) do to publish
`v1.0.0`. It does not repeat the details in
[release-checklist.md](release-checklist.md); it links to them. Nothing here has
been done for you, and this document does not claim that any GitHub setting is
configured.

Read this first:

- **Pushing the tag (step 4) is the step that starts the release build.** Until
  then nothing is built or published.
- The release workflow creates a **draft** release. Nothing is public until you
  click **Publish release** (step 6).
- **1.0.0 publishes the Windows installer only.** macOS installers have never
  been tested by the author, so they are not built or published in 1.0.0. To
  re-enable them later, follow the comment above the build matrix in
  `.github/workflows/release.yml`, and only after the macOS installers have
  been tested.
- The installer is not code-signed; users will see a Windows SmartScreen
  warning (see [user-guide.md](user-guide.md), section 1).

## 1. One-time GitHub settings (before the first tag)

These live on GitHub and cannot be set from code. Do all of them, in this order
of importance, and tick the boxes in
[release-checklist.md](release-checklist.md), Part A:

- [ ] **A1** Protect your account (passkey/2FA, recovery codes, remove old tokens).
- [ ] **A2** Ruleset for `main` (pull request required, required CI checks, no force-push).
- [ ] **A3** Ruleset for release tags `v*` (only you can create them).
- [ ] **A4** Actions settings (allowed actions, fork PR approval, read-only default token).
- [ ] **A5** Environment `release` with you as required reviewer and tags `v*` only.
      **Do this before pushing any tag.** If the environment does not exist,
      GitHub creates it without protection the first time the workflow uses it
      and the publish job would run without waiting for you.
- [ ] **A6** Security features (Dependabot, secret scanning, private vulnerability reporting).
- [ ] **A7** Review collaborators and integrations.

At least A2, A3 and A5 are required for the release process below to behave as
described. The first pull request in step 3 is a good moment to confirm that the
required checks from A2 show up.

## 2. Confirm the Windows test

1. Open the repository **Actions** tab, choose the latest successful **Dev build**
   run on `develop` (it must be built from the `develop` commit you are about to
   merge; the commit you tag later is the merge commit on `main`, which has
   the same content but a different SHA), and download the artifact. Steps for this are in [dev-setup.md](dev-setup.md).
2. Install it on a real Windows machine and run all of
   [manual-test.md](manual-test.md), including items 34 to 36 (keyboard keys
   and layout).
3. [ ] Every item passed. If something fails, fix it on `develop` and repeat
   from this step with the new Dev build.

## 3. Pull request `develop` to `main`

1. On GitHub, open a pull request from `develop` into `main`. Check that the
   version in `package.json`, `src-tauri/tauri.conf.json`,
   `src-tauri/Cargo.toml` and `core/Cargo.toml` is `1.0.0` and that [CHANGELOG.md](../CHANGELOG.md)
   says what you want users to read.
2. Wait for CI to pass (all checks required by A2).
3. Merge it. Note the commit that is now at the head of `main`.

Why a pull request is not optional: the first job of
`.github/workflows/release.yml` (`preflight`) refuses any tag whose commit is
not on the default branch. Its comment and rule read:

> Refuse tags that point at commits not on the default branch, i.e. code that
> never went through a pull request into main.

and it fails with `Tagged commit $SHA is not on $DEFAULT_BRANCH` unless
`gh api repos/$REPO/compare/$DEFAULT_BRANCH...$SHA` reports a status of
`identical` or `behind`. So tag the commit that is on `main`, not a commit that
exists only on `develop`. (If you merge with "Squash" or "Rebase", the commit on
`main` is a new commit: tag that one, not the old `develop` head.)

## 4. Tag `v1.0.0` (this starts the release build)

Run on your computer, after the merge:

```
git switch main
git pull
git log --oneline -1          # check this is the merge commit you expect
git tag -a v1.0.0 -m "Contact Tray 1.0.0"   # annotated tag
# or the lightweight form: git tag v1.0.0
git push origin v1.0.0
```

**The `git push origin v1.0.0` line starts the build.** Push only this one
tag (not `--tags`). The tag must match the bundle version: the publish job
strips the leading `v` and expects installer file names containing `1.0.0`
(`Contact-Tray_1.0.0_x64-setup.exe`). That name comes from `version` in
`src-tauri/tauri.conf.json`, which is `1.0.0`.

Then check the run as in [release-checklist.md](release-checklist.md), Part B
step 3: **Actions** then **Release**; the actor must be you, and `preflight` and
the single `build` job (`build (windows-x64)`) must be green.

**If a tag `v1.0.0` was already pushed before the Windows-only change and that
run failed or was cancelled, and nothing was ever published** (no draft, no
public release): delete the tag, then re-tag after the fix is merged to
`main`:

```
git push origin :refs/tags/v1.0.0
git tag -d v1.0.0
```

and then repeat step 4 from `git switch main`. Reusing the tag name is allowed
**only** because nothing was ever published under it. Never do this for a tag
that has a published release or that anyone may have downloaded from.

## 5. Approve the `release` environment

When the `publish` job shows **Waiting for review**, open it, choose **Review
deployments**, tick `release` and **Approve and deploy**. Approve only a run you
started. If `publish` did **not** wait, the environment is unprotected: stop,
delete the draft it created, fix A5 and start again (Part B step 4).

## 6. Verify the draft, then publish

1. **Releases** then the draft `Contact Tray v1.0.0`. It must have exactly
   2 uploaded files (GitHub also lists its automatically generated "Source code"
   zip and tar.gz archives; those are not ours): `Contact-Tray_1.0.0_x64-setup.exe`
   and `SHA256SUMS.txt`.
2. Compare `SHA256SUMS.txt` with the checksums printed in the `publish` job log,
   download the files and check them (commands in
   [release-checklist.md](release-checklist.md), Part B step 5).
3. Read what is in the release: `git log` and `git diff --stat` as in Part B
   step 6 (for a first release, review the whole history you are not sure about).
4. Install the downloaded `.exe` once more on Windows and run a short pass of
   [manual-test.md](manual-test.md) (first run, add, search, edit, delete).
5. Edit the draft notes if you want (they already say the release is Windows
   only and that macOS installers are untested and not included), then click
   **Publish release**.

## 7. If something goes wrong

Follow [release-checklist.md](release-checklist.md), **Part C: if something goes
wrong** (stop the spread, secure the account, find the cause, tell users, release
a fixed version). If only the build or checksums look wrong and nothing was
published, delete the draft release and the tag
(`git push origin :refs/tags/v1.0.0`), fix the cause on `develop`, and start again
from step 3 with a new commit. Do not move or reuse a tag that was ever published.
