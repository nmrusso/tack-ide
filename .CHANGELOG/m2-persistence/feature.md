# M2 — Persistence and restore

## Context
M1 keeps projects and sessions in memory: a restart loses everything. M2 stores them in SQLite and,
on launch, offers to restore the sessions that were open, resuming each CLI conversation.

## Behavior
- On start, before any module is built, the app opens `~/.local/share/ai-sessions-ide/state.db`
  (created on a fresh install) and applies the migrations embedded in the binary.
- When migrations are pending on an existing database, it is first copied to
  `state.db.bak-<from_version>`; only the last 3 backups are kept.
- A failed migration puts the backup back (or removes a database this start created) and the UI shows
  a blocking error with the log folder; nothing is saved on that run.
- A database written by a newer version of the app is opened read-only and the UI says so.
- Projects reopen on launch and a dialog lists the sessions that were open (name, project, provider,
  last activity) with "Restore all" preselected; a closed-by-user session is never offered.
- Claude sessions resume with `claude --resume <uuid>`; Codex with `codex resume <id>` once its id was
  bound from its rollout file, otherwise they say why they cannot be restored.
- Recent projects are listed on the welcome screen. Settings values carry `schema_version` and are
  upgraded on read.

## Acceptance Criteria
See PLAN.md › Acceptance (same lines).

## Key Decisions
- `crates/storage` is a storage kernel, not a layered module: it owns the database file, the embedded
  migrations and the startup sequence. The arch gate exempts it from every rule (it is infrastructure)
  and forbids domains from depending on it.
- `Database::open` never fails: its outcome is a `StorageStatus` (`Ready`, `NewerThanApp`, `Failed`).
  Only `Ready` gives a writable pool; `NewerThanApp` reads the file with `query_only`; `Failed` gives an
  empty read-only in-memory pool so the app still starts and shows the error.
- Backups use `VACUUM INTO` (a consistent copy including WAL pages); rotation keeps the 3 highest
  versions and never the one just taken.
- Migrations are forward-only, one transaction each, named `<YYYYMMDDHHMMSS>_<module>_<what>.sql`.
  Tables are `STRICT`; ids are UUID text, timestamps integer milliseconds (UTC), booleans 0/1.
- No `CHECK` on open-ended values (provider, session status): adding one must not need a table rebuild.
- Columns for features not built yet (project worktree mode/template, workflow profile) are added by the
  migrations of those features, not reserved now.
- Settings rows carry a `schema_version` column next to `value_json`.
- The UI learns the startup outcome by calling `get_storage_status` once (no event: no race with the
  UI's listeners).
- `sqlx` runtime queries only (no compile-time `query!`), so building never needs a database.
- Ports stay synchronous (M1 handlers and their tests unchanged); `Sqlite*Repository` adapters run
  `sqlx` through `storage::run_blocking` (a process-wide runtime owned by the storage kernel, so
  connections always go back to the pool; from inside a runtime it waits on a helper thread).
- Project and session repositories load their rows once, when the module is built, then serve reads
  from memory and write each save to SQLite before memory (a session's terminal only exists in the
  run that started it). Settings read and write the table on each call.
- A database that only accepts reads (`NewerThanApp`, `Failed`, or rows that cannot be loaded) makes
  every save fail with a typed `StorageReadOnly` error, `storageReadOnly` for the UI; nothing changes
  in memory. Reads keep working.
- Recent projects include the open ones, flagged `isOpen`, most recently opened first, at most 10
  (the welcome screen shows when none is open; the flag lets other screens mark them).
- Sessions: quitting never sets `closed_at`; only the user closes a session. On start the sessions
  without `closed_at` are loaded without a terminal: one saved `starting` / `running` becomes
  `Interrupted` (new `SessionStatus` value, `{ state: "interrupted" }` for the UI); `exited` /
  `failed` keep their code / message. Closed sessions stay in the table and are not loaded. An
  unknown stored status (a newer app's) reads as `Interrupted`; a row with an unknown provider is
  skipped.
- Settings: a minimal `crates/settings` module. Each setting has a `SettingDefinition` (key + pure
  upgrades `vN → vN+1`, current version = upgrades + 1); `SettingStore` (domain service) upgrades on
  read and writes back. A value of a newer or unusable shape is not guessed: the UI language falls
  back to `system`. First setting: `ui.language` (`"system" | "en" | "es"`), commands
  `get_ui_language` / `set_ui_language`.
- Arch gate: `storage-only-in-infrastructure` forbids `sqlx` / `storage` in `application` and
  `presentation` (domain already by `domain-is-pure`).
- Restore is one call per session, `restore_session(command, onOutput)`: each resumed CLI needs its
  own output `Channel`, like `create_session` (TECHNICAL.md §3.5 names the use case
  `RestoreSessions`; the UI restores a selection by calling it once per session). The dialog reads
  `list_restorable_sessions` and closes the unselected ones with `discard_restorable_sessions`
  (closed as by the user: never offered again).
- "Awaiting restore" is a state of the entity, not stored: an open session loaded from a previous
  run awaits restore until it is resumed, restarted or discarded. Sessions of the current run are
  never offered. Exited and failed sessions of the previous run are offered too (their CLI
  conversation can still be resumed).
- Resume is a `LaunchMode` of the Provider module's `PlanLaunch`: Claude
  `claude --resume <uuid> [--name <name>]`, Codex `codex resume <id>` (no name). A resumed session
  keeps its CLI session id; a restart still starts a new one.
- A session cannot be restored (`notRestorableReason`) when it has no CLI session id
  (`providerSessionUnknown`: a Codex session never bound) or its project's folder is gone
  (`projectRootMissing`). Restoring a session of a closed project opens the project again (by its
  root, same id); a project the Project module does not know is listed by the session's folder.
- Codex id discovery lives in the Provider module (`ProviderSessionLocator` port,
  `LocateProviderSession` query, `CodexRolloutLocator`): it polls `$CODEX_HOME/sessions`
  (`~/.codex/sessions`, from the login-shell environment) every 250 ms for up to 5 minutes, scans
  the day folders from the day before the launch to the day after now (Codex names them in local
  time), reads only the first line of each `rollout-*.jsonl` (`session_meta`, older top-level shape
  accepted) and takes the earliest session whose `cwd` is the session's and whose start is at or
  after the launch (whole seconds), excluding ids bound to other sessions. Polling, not `notify`:
  no new dependency. Tests and modules built without `locating_sessions_in` discover nothing.
- Binding is triggered when a session starts running (`OnSessionStatusChanged` → `BindProviderSession`
  on a blocking thread); the handler does nothing for sessions whose id is known. A bound id is
  saved and reaches the UI as `sessionChangedEvent` `providerSessionBound`.
- Quitting: before the terminals are killed, the composition root sends `InterruptSessions`: live
  sessions are saved `interrupted` and leave their terminal behind, so the exits the kill causes
  change nothing (before, they were saved `exited` with code 1).
