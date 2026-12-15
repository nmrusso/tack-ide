# M2 — Persistence and restore

Goal: projects, sessions and settings survive restarts; on launch the app offers to restore the sessions that were open, resuming each CLI conversation.

Doc refs: TECHNICAL.md §1.1 (R4), §3.5 Session/Project/Provider, §4.2, §6 and §6.1 (migrations and upgrades).

Scope notes: branched from M1 backend (sessions UI is being built in parallel on m1-sessions; the restore dialog UI is T4 here and will be reconciled on merge).

## Acceptance
- [x] Given a fresh install, When the app starts, Then `~/.local/share/ai-sessions-ide/state.db` is created by embedded migrations.
- [x] Given pending migrations, When the app starts, Then the DB is backed up (`state.db.bak-<version>`, last 3 kept) before migrating; a failed migration restores the backup and reports the error; a DB newer than the binary is opened read-only with a clear message.
- [x] Given open projects and sessions, When I quit and relaunch, Then the projects reopen and a dialog lists the sessions that were open (name, project, provider, last activity) with "Restore all" preselected.
- [x] Given I restore a Claude session, Then it runs `claude --resume <uuid>` (plus `--name`) in its cwd; a Codex session runs `codex resume <id>` when its id was bound, otherwise it is not restorable and says why.
- [x] Given a Codex session started by the app, When its rollout file appears under `~/.codex/sessions/`, Then the session gets its provider session id bound (matched by cwd and start time).
- [x] Given I close a session myself, Then it is not offered for restore.
- [x] Recent projects are listed on the welcome screen.
- [x] Settings values carry `schema_version` and are upgraded on read.
- [x] Gate green.

## Tasks
- [x] T1 Storage kernel and migrations — agent: rust-feature-builder
  - Scope: SQLite via `sqlx` (runtime-tokio, sqlite, migrate), embedded migrations in `migrations/`, startup sequence (backup → migrate → downgrade guard), a pool provided by the composition root; a non-layered infra crate (e.g. `crates/storage`) classified like the kernel in arch-tests; migration tests with seeded fixtures.
- [x] T2 SQLite repositories for projects, sessions and settings — agent: rust-feature-builder
  - Scope: `Sqlite*Repository` behind the existing ports (in-memory ones stay for tests), project recents (`is_open`, `last_opened_at`, `ListRecentProjects`), sessions open/closed-by-user semantics, settings key/value with `schema_version` upgrade functions.
  - Depends on: T1
- [x] T3 Restore and resume — agent: rust-feature-builder
  - Scope: `LaunchPlan` resume (Claude `--resume`, Codex `resume <id>`), `ListRestorableSessions`, `RestoreSessions`, `BindProviderSession` with a Codex rollout locator (`ProviderSessionLocator`, watch `~/.codex/sessions/` by cwd + start time; fake dir in tests), app close keeps sessions open (not closed by user).
  - Depends on: T2
- [x] T4 Restore dialog, recents and persisted language (UI) — agent: ui-feature-builder
  - Depends on: T3

## Merge notes
- With M3: Codex `notify` payload carries `thread-id` → use it to bind the provider session (more reliable than rollout discovery).
