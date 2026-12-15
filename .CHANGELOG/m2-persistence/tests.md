# M2 — Tests

## Test Scenarios
| Id | Layer | Given / When / Then | Test file |
| -- | ----- | ------------------- | --------- |
| S1 | infra | Fresh install: the file is created, every migration applied, no backup, pool writable | `crates/storage/tests/startup.rs`, `crates/storage/tests/embedded_migrations.rs` |
| S2 | infra | Up-to-date database: opens without migrating or backing up | `crates/storage/tests/startup.rs` |
| S3 | infra | Upgrade: backup `state.db.bak-<from>` taken before migrating, data kept in both | `crates/storage/tests/startup.rs` |
| S4 | infra | Backup rotation keeps the 3 highest versions (numeric, not by name; foreign files untouched) | `crates/storage/tests/startup.rs` |
| S5 | infra | A failed migration restores the backup (even migrations committed before it are undone) and reports the failing version; nothing is written afterwards | `crates/storage/tests/startup.rs` |
| S6 | infra | A failed migration on a fresh install leaves no file behind | `crates/storage/tests/startup.rs` |
| S7 | infra | A database newer than the app → `NewerThanApp`, reads work, writes refused, file unchanged, no backup | `crates/storage/tests/startup.rs` |
| S8 | infra | A file that is not a database / a folder that cannot be created / no data dir → `Failed`, file untouched | `crates/storage/tests/startup.rs` |
| S9 | infra | Pool in WAL mode with foreign keys on; closing checkpoints | `crates/storage/tests/startup.rs` |
| S10 | infra | Migration files are named `<YYYYMMDDHHMMSS>_<module>_<what>.sql` and all embedded | `crates/storage/tests/embedded_migrations.rs` |
| S11 | infra | Fresh install creates `projects`, `sessions`, `settings` with the §6 columns; sessions need a project (FK) | `crates/storage/tests/embedded_migrations.rs` |
| S12 | infra | Each embedded migration applied on a DB seeded with the previous schema keeps its data | `crates/storage/tests/embedded_migrations.rs` |
| S13 | integration | `get_storage_status` reports `ready` / `newerThanApp` (with path) / `failed` (with log dir) through the invoke handler | `apps/desktop/src-tauri/tests/storage_status.rs` |
| S14 | gate | `storage` is classified as the storage kernel (exempt from layer and purity rules) and domains may not use it | `crates/arch-tests/tests/fixtures.rs` |
| S16 | infra | `run_blocking` runs queries from plain code, a current-thread runtime and runtime workers without leaking connections; `accepts_writes` / `is_read_only` tell a read-only pool and a refused write | `crates/storage/tests/blocking_access.rs` |
| S17 | gate | `storage-only-in-infrastructure`: `application` / `presentation` using `sqlx` or `storage` are flagged; `infrastructure` and `wiring` are not | `crates/arch-tests/tests/fixtures.rs` |
| S18 | domain | `Project` keeps `created_at` on reopen and moves `last_opened_at`; rehydration keeps every field | `crates/projects/src/domain/model/project.rs` |
| S19 | application | Recent projects: most recently opened first, open ones flagged, reopen moves to the top, at most 10 | `crates/projects/tests/application/list_recent_projects.rs` |
| S20 | infra | Projects open when the app quit are open after a restart; closing keeps the row (`is_open = 0`); reopening keeps id and `created_at`; recents survive a restart | `crates/projects/tests/infrastructure/sqlite_projects.rs` |
| S21 | infra | Read-only (newer than app) and failed databases: projects listed, every change `StorageReadOnly`, nothing changed | `crates/projects/tests/infrastructure/sqlite_projects.rs` |
| S22 | domain | A session from a previous run: starting/running → `Interrupted` (everything else kept, no terminal); exited/failed/interrupted keep their status; an interrupted session ignores terminal reports, restarts and closes without a terminal | `crates/sessions/src/domain/model/session.rs` |
| S23 | infra | Quitting leaves `closed_at` unset; after a restart a running session is open and `interrupted` with name, ids, cwd and tab order kept; exited/failed keep code/message; a user-closed session keeps its row but is not loaded; names and tab order survive; new tabs go after restored ones; unknown status → interrupted, unknown provider → skipped | `crates/sessions/tests/infrastructure/sqlite_sessions.rs` |
| S24 | infra | Read-only database: sessions listed, create/rename/close `StorageReadOnly`, nothing started or changed | `crates/sessions/tests/infrastructure/sqlite_sessions.rs` |
| S25 | domain | Setting upgrades with a fake key: applied one version at a time from the stored one, written back once, current not rewritten, newer/0 refused, failing upgrade named, read-only write-back still returns the value | `crates/settings/src/domain/model/setting_definition.rs`, `crates/settings/src/domain/services/setting_store.rs` |
| S26 | application | UI language: `system` until set, set then read back, plain-string JSON | `crates/settings/tests/application/ui_language.rs` |
| S27 | infra | UI language persisted as `("\"en\"", 1)` across restarts; unknown value and newer shape read as `system` (newer left untouched); read-only reads but refuses `set` | `crates/settings/tests/infrastructure/sqlite_settings.rs` |
| S28 | integration | `list_recent_projects`, `get_ui_language` / `set_ui_language` through the invoke handler; read-only database → `{ kind: "storageReadOnly" }` from `open_project` and `set_ui_language` | `apps/desktop/src-tauri/tests/persistence_commands.rs` |
| S29 | domain | `LaunchPlan` resume: Claude `--resume <uuid>` (+ trimmed `--name`, UUID checked), Codex `resume <id>` (name ignored, id required); `plan` picks new or resume | `crates/providers/src/domain/services/launch_plan.rs`, `crates/providers/tests/application/plan_launch.rs` |
| S30 | infra | Codex rollout locator on a temporary sessions folder: finds the session of the cwd started after the launch; ignores other cwds, earlier starts, excluded ids, other files; earliest wins; whole-second and offset timestamps; older top-level shape; recorded 0.169 first line; half-written / garbage lines; previous day folder; waits for the file and gives up after its timeout; Claude and no folder find nothing at once; `$CODEX_HOME` / `~/.codex` folder | `crates/providers/tests/infrastructure/codex_rollout_locator.rs` |
| S31 | domain | Awaiting restore only for open sessions of a previous run; resume keeps the CLI id and launches a resume (once); no id → `providerSessionUnknown`; discard only awaiting ones; bind once (same id no-op, another refused, closed refused); Codex launched in this run needs an id until bound; quit interrupts live sessions (terminal left behind, start refused) and leaves the rest | `crates/sessions/src/domain/model/session.rs` |
| S32 | application | List restorable (project, status, last activity, restorable/reason), restore (resume launch, events, once), Codex bound vs unbound, project folder gone, closed project reopened, unknown project not resumed elsewhere, failed resume, discard (all-or-nothing) | `crates/sessions/tests/application/restore_sessions.rs` |
| S33 | application | Bind: Codex gets the id found for its cwd and launch (other sessions' ids excluded), Claude/closed/unknown not looked for, nothing found changes nothing | `crates/sessions/tests/application/bind_provider_session.rs` |
| S34 | application | Quit interrupts live sessions only; the later exit of their terminal changes nothing; twice interrupts nothing more | `crates/sessions/tests/application/interrupt_sessions.rs` |
| S35 | presentation | A Codex session that starts running gets its id bound through its own event bus; a Claude one is not looked for | `crates/sessions/tests/presentation/event_handlers.rs` |
| S36 | infra | Across restarts on SQLite: offered, restored (saved running) or discarded (closed, never back); quit saves `interrupted` despite a later exit; a bound Codex id survives; read-only database offers but refuses restore/discard | `crates/sessions/tests/infrastructure/sqlite_sessions.rs` |
| S37 | infra | Real modules and PTYs: a restarted app resumes Claude with `--resume <uuid> --name <name>`; a fake Codex writes its rollout file, the id is bound, and after a restart it runs `resume <id>` | `crates/sessions/tests/infrastructure/real_session.rs` |
| S38 | integration | Through the invoke handler after a restart: `list_open_projects` returns the project open at quit, `list_restorable_sessions`, `restore_session` (running, same CLI id; again → `notRestorable`), `discard_restorable_sessions` | `apps/desktop/src-tauri/tests/session_commands.rs` |
| S39 | integration | Closing the app saves a running session `interrupted`, not `exited` (fails without `InterruptSessions` on exit) | `apps/desktop/src-tauri/tests/shutdown.rs` |
| S40 | ui | Storage status asked once; `failed` blocks until "Continue without saving"; `newerThanApp` and continued-after-failure turn saving off; an unanswered status does not block | `apps/desktop/ui/src/storage/store/storageStore.test.ts` |
| S41 | ui | Failure screen shows the error, data file, restored backup and log folder (unknown paths left out), focuses "Continue without saving"; the banner says a newer app wrote the data (both versions) or that nothing is saved on this run; Spanish | `apps/desktop/ui/src/storage/components/storage.test.tsx` |
| S42 | ui | UI language read from the backend at startup (unreadable → `system`), a change applies at once and is saved with `setUiLanguage`; a refused save keeps it for the run and says why | `apps/desktop/ui/src/settings/store/settingsStore.test.ts` |
| S43 | ui | Restore store: opens only with sessions, restorable ones preselected, blocked ones never toggled; restores the selection in order then discards the rest; failures stay listed with their reason; Not now changes nothing; Discard all closes every listed session; busy ignores a second request | `apps/desktop/ui/src/sessions/store/restoreStore.test.ts` |
| S44 | ui | Restore dialog: grouped by project, name or "<Provider> session", provider icon, relative last activity, blocked rows disabled with the reason, closed-project note; Restore selected focused, Enter restores (also from a checkbox), Escape = Not now, Discard all, errors shown; default restore resumes at 80×24 and keeps the output; Spanish | `apps/desktop/ui/src/sessions/components/RestoreSessionsDialog.test.tsx` |
| S45 | ui | Restored output kept per session until a terminal takes it (replay then live), released terminals buffer again, oldest dropped beyond 1 MiB, forgotten on close | `apps/desktop/ui/src/sessions/store/restoredSessionOutputs.test.ts` |
| S46 | ui | Recent projects on the welcome screen: listed most recent first with folder and relative time, open ones flagged, click reopens without the picker, errors explained with the folder; store `loadRecents` / `openPath`; Spanish | `apps/desktop/ui/src/projects/components/WelcomeScreen.test.tsx`, `apps/desktop/ui/src/projects/store/projectsStore.test.ts` |
| S47 | ui | App startup: failed storage shows only its screen, then the app under the banner with no restore offered; newer database: banner, no dialog; ready: dialog offered, restoring reads the open projects again; language change saved | `apps/desktop/ui/src/App.test.tsx` |
| S48 | ui | Relative and absolute times in the UI language (`Intl`), clock skew reads as now | `apps/desktop/ui/src/shared/lib/relativeTime.test.ts` |
| S15 | gate | `arch-check` green | — |

## Coverage Notes
Every database lives in a per-test temporary folder; no test touches `~/.local/share/ai-sessions-ide`.
Codex sessions folders are temporary too (no test reads `~/.codex`); real CLIs are never run (fake
`claude` / `codex` scripts). The recorded Codex 0.169 first line is synthetic, shaped after the
format the CLI documents (`session_meta.payload.{id,cwd,timestamp}`); replace it with a real one.
Startup failure paths use migration sets built in code (`Migrator::with_migrations`), not the embedded ones.
UI tests (S40–S48) mock each module's `api/` file; no test calls Tauri. The restore dialog is mounted
minimally in `App.tsx` (marked `M2`): the restored sessions' tabs and terminals come with the M1
sessions UI, which takes their output from `restoredSessionOutputs` after the merge.
