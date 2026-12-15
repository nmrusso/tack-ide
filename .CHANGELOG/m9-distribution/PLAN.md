# M9 — Distribution

Goal: installable builds — AppImage (signed, in-app updater with confirmation) and `.deb` — produced by CI,
with the `aiside-hook` binary bundled, and a non-blocking notice when the detected Claude/Codex CLI version is
outside the tested range.

Doc refs: TECHNICAL.md §6.1 (External formats, App updates), §8 (M9 row).

Scope notes: base `integration` 3108224. No release is published and nothing is pushed: CI is a workflow
file that runs on tags. The signing private key never enters the repo; the public key and the update
endpoint are build-time inputs, and without them the updater is off.

## Acceptance
- [ ] Given `pnpm -C apps/desktop tauri build`, Then a `.deb` and an AppImage are produced, both containing `aiside-hook` next to the main binary, and the app finds it at runtime (dev and bundled paths). (Not verified yet: the bundle configuration is covered by tests; a real build is the publishing step's.)
- [ ] Given the `.deb` installed, Then the app runs from the menu (desktop entry, icon) and hooks reach the app. (Not verified yet: needs an installed `.deb`; publishing step.)
- [ ] Given an AppImage built with an updater public key and endpoint, When a newer signed release exists, Then on startup the app shows "Update available" and installs only after the user confirms; the update applies on the next start and open sessions come back through the restore flow. (Not verified yet: needs a signed release; publishing step.)
- [x] Given a build without updater key/endpoint, or the `.deb`, Then no update check runs.
- [x] Given a detected CLI version outside the tested range, Then a non-blocking notice says the version is untested; inside the range, nothing is shown.
- [ ] Given a `v*` tag, Then the CI workflow runs the gate and builds both artifacts (signed when the secret exists) and drafts a release with `latest.json`. (Not verified yet: the workflow has not run on a tag; publishing step.)
- [x] Gate green.

## Tasks
- [x] T1 Packaging, updater and CLI range (backend + build) — agent: rust-feature-builder
  - Scope: `externalBin` for `aiside-hook` (target-triple naming, build script step), runtime resolution of the hook path (bundled next to the exe → dev `target/`); `tauri-plugin-updater` + `tauri-plugin-process` registered only when the build has a pubkey + endpoint (compile-time env, e.g. `AISIDE_UPDATER_PUBKEY`, `AISIDE_UPDATER_ENDPOINT`) and only for AppImage (`APPIMAGE` env present); commands `check_for_update` / `install_update` (download + install, apply on next start) and event `update-available`; providers: tested version range per CLI as data (`claude` 2.1.x, `codex` 0.169.x) + `cliCompatibility` in the provider view; `.deb` desktop entry/categories; `.github/workflows/release.yml` (gate → `tauri build` → signed artifacts + `latest.json` → draft release) ; `docs/RELEASING.md` (generate key with `tauri signer generate`, secrets to set, how to cut a release).
  - Done when: tests for hook path resolution, updater gating (no key → off; not AppImage → off), version range check; a local `tauri build` produces both bundles (report sizes and paths); gate green.
- [x] T2 Update and compatibility UI — agent: ui-feature-builder
  - Depends on: T1
  - Scope: "Update available" banner/dialog (version, notes, Install / Later), progress, "Restart to update"; untested-CLI notice in the New session dialog and status bar (dismissible per version); i18n en+es.
  - Done when: Vitest under StrictMode; headless screenshots; gate green.
