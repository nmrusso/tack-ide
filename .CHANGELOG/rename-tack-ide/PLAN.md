# Rename to Tack IDE

Goal: the product is called **Tack IDE** everywhere (UI, binaries, packages, paths, docs, site), and a user of
the old build keeps every session, session set, setting and UI preference after upgrading.
Doc refs: TECHNICAL.md §1, §3.4, §3.5 (Provider / hook program, socket paths, preview profiles), §6 (state.db
location), §6.1 (migrations and upgrades); docs/RELEASING.md.

## Names

| What | Old | New |
|---|---|---|
| Display name | AI Sessions IDE | Tack IDE |
| Slug (package, main binary, data/runtime folders, log prefix, storage prefix) | `ai-sessions-ide` | `tack-ide` |
| Rust lib crate | `ai_sessions_ide_lib` | `tack_ide_lib` |
| Hook program | `aiside-hook` (`apps/aiside-hook`) | `tack-hook` (`apps/tack-hook`) |
| Env vars / CI variables | `AISIDE_*` | `TACK_*` |
| Bundle identifier | `dev.aisessionsides.desktop` | `io.github.nmrusso.tack-ide` |
| Release files | `ai-sessions-ide_<v>_amd64.*` | `tack-ide_<v>_amd64.*` |
| Project folder (workflow profile) | `<repo>/.aiside/workflow.toml` | `<repo>/.tack/workflow.toml` (old one still read) |

Shell-facing name: "Tack" alone only where a short label is needed (e.g. the hook program); the product is
always "Tack IDE".

## Acceptance
- [x] Given the app, When it starts, Then the window title, desktop entry, About text and `app.name` say "Tack IDE".
- [x] Given a build, When it is bundled, Then the main binary is `tack-ide`, the hook program `tack-hook` sits next to it and is found there, and the release files are `tack-ide_<v>_amd64.AppImage/.deb`.
- [x] Given a session started by the app, When its CLI fires a hook, Then `tack-hook` reaches the app through `$TACK_HOOK_SOCKET` (else `$XDG_RUNTIME_DIR/tack-ide/hooks.sock`, else `/tmp/tack-ide-<uid>/hooks.sock`) with `TACK_SESSION_ID`, and status updates work as before.
- [x] Given an old data folder `<data>/ai-sessions-ide` and no `<data>/tack-ide`, When the new app starts, Then the folder is moved to `<data>/tack-ide` before anything opens it, and sessions, session sets, settings, logs and preview profiles are all there.
- [x] Given an old build still running (its instance lock held), When the new app starts, Then nothing is moved, the new app does not start on an empty state, and the user is told to close the old app.
- [x] Given both folders exist, When the new app starts, Then nothing is moved or merged and the new folder is used; the old one is left untouched and logged.
- [x] Given a failed move (e.g. permission denied), When the new app starts, Then the old folder is left intact and the error is shown and logged; no partial copy is used.
- [x] Given UI preferences saved under `ai-sessions-ide.<name>` in the old webview's storage, When the new app starts, Then they are available under `tack-ide.<name>` (panel layout, saved pane layouts, etc.).
- [x] Given the webview data folders of the old identifier (`<data>/dev.aisessionsides.desktop`, `<cache>/dev.aisessionsides.desktop`), When the new app starts with no folders for the new identifier, Then they are moved so local storage survives the identifier change.
- [x] Given a repository with only `.aiside/workflow.toml`, When the app reads its workflow profile, Then it is used (and watched) as before; new profiles and exports are written to `.tack/workflow.toml`; when both exist `.tack/` wins.
- [x] Given the repo, When `git grep -iE "ai-sessions-ide|ai_sessions_ide|AI Sessions IDE|aiside"` runs, Then it only hits the migration code, the `.aiside/` legacy read in workflows, their tests, the migration docs, and `.CHANGELOG/` history.

## Tasks
- [x] T1 Rename the backend, binaries, env vars, identifier and release — agent: rust-feature-builder
  - Scope: root `Cargo.toml`/`Cargo.lock`, `apps/desktop/src-tauri` (package `tack-ide`, lib `tack_ide_lib`, `tauri.conf.json` productName/mainBinaryName/title/identifier, every path constant and log prefix), `apps/aiside-hook` → `apps/tack-hook` (binary `tack-hook`, lookup next to the main binary, socket path, `TACK_*` env), every `AISIDE_*` in crates and apps → `TACK_*` (session env, hook socket/budget/decision wait, updater pubkey/endpoint, bindings update flag), `.github/workflows/release.yml` (file names, title, `TACK_UPDATER_*`), `package.json` scripts that name the binary or the bindings flag, test fixtures. Regenerate `bindings.ts` if anything in it changes.
  - Depends on: —
  - Done when: acceptance lines 1 (backend side), 2 and 3 covered by tests (hook lookup, socket path resolution, session env, bundle config check); no `AISIDE_`/`aiside`/`ai-sessions-ide` left outside T2's migration constants; gate green.
- [x] T2 Move the user's data from the old name on first start — agent: rust-feature-builder
  - Scope: `apps/desktop/src-tauri` startup (before the instance lock, logging, DB and webview open): a small `legacy_data` migration: data folder, webview data/cache folders of the old identifier; refuse while the old instance lock is held; never merge; log every outcome; error surfaced through the existing failed-setup path. Old names live only here as constants.
  - Depends on: T1
  - Done when: acceptance lines 4–7 and 9 covered by tests against temp folders (no real `~/.local/share` touched); gate green.
- [x] T3 Rename the UI and carry old preferences over — agent: ui-feature-builder
  - Scope: `apps/desktop/ui`: `app.name` (en/es) and every "AI Sessions IDE" text (workflows notice, catalogs snapshots), storage prefix `tack-ide.` with a one-time copy of `ai-sessions-ide.*` keys (old keys removed after a successful copy; never overwrite an existing new key), package names, demo mode labels, tests.
  - Depends on: T1 (bindings)
  - Done when: acceptance lines 1 (UI side) and 8 covered by tests; gate green.
- [x] T4 Rename docs, skills and agent instructions — agent: rust-feature-builder
  - Scope: `docs/TECHNICAL.md`, `docs/RELEASING.md`, project `CLAUDE.md`, `.claude/skills/**`, `.claude/agents/**`, README if any, `site/` is NOT here (separate branch). Add a short "Upgrading from the old name" note to TECHNICAL §6.1. Leave `.CHANGELOG/` history alone.
  - Depends on: T1, T2, T3 (documents what they did)
  - Done when: acceptance line 10 holds; gate green.
- [x] T5 Rename the site — agent: ui-feature-builder (site branch)
  - Scope: `site/`, demo/capture labels on `site-media`; recapture shots whose UI shows the name (title bar, About).
  - Depends on: T3 merged into integration
  - Done when: page and media say Tack IDE; install commands use the new file names.

T1 runs first; T2 and T3 run in parallel after it; T4 after both; T5 after T3.

## Follow-ups
- T1: rename the GitHub repo variables to `TACK_UPDATER_PUBKEY` / `TACK_UPDATER_ENDPOINT` when the repo is set up (else releases build unsigned, updates off).
- T3: workflow profile error messages in the UI name `.tack/workflow.toml` even in a repo that only has the legacy `.aiside/` file; the backend errors would need a path field to show the real one.
- T4: the `.deb` package name changed (`tack-ide`); installing it does not remove an installed old package. Note it in the release notes of the first release if anyone had the old one.
