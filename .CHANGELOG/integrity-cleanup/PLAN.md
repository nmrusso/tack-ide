# Integrity cleanup — fix the real bugs, then pay down duplication and drift (Rust, then UI)

Goal: every finding of the seven code-integrity reviews (R1–R7, commit f67ec23) is fixed, scheduled below,
or explicitly handed to the security review or the publishing step; the gate stays green after every task
and ends stricter than today (clippy lint set, new Rust arch rules, a strict UI architecture test).

Doc refs: TECHNICAL.md §3.1–3.6 (backend architecture and gate), §5 (frontend), §6 (persistence), §7
(skills and subagents); skills `architecture-guide`, `module-guide`, `arch-check`.

Source ids: `R<report>-<row>` (R1 Rust core, R2 Rust features, R3 Rust app/arch-tests, R4 UI core,
R5 UI features, R6 UI target architecture with migration steps `S0…S11`, R7 repo hygiene). Every task is
written to stand alone; the report ids are traceability only. A full id → task map is at the end.

Path shorthands: `ui/` = `apps/desktop/ui/src/`, `tauri/` = `apps/desktop/src-tauri/`.

Effort: S ≤ half a day, M ≈ one day. No task is larger; bigger items were split.

## Acceptance
- [x] Given an editor save that fails part-way (unwritable temp, I/O error), when it fails, then the file on disk is unchanged. (T1)
- [x] Given a language server being located or started (slow login shell), when another server is sent a message or stopped, then the call returns without waiting for it and the UI does not freeze. (T2)
- [x] Given a run that is restarting, when Restart or Start is pressed again, then the run has exactly one live terminal and none is orphaned. (T3)
- [x] Given a terminal exits, then nothing of it stays in memory (record, output counters). (T4)
- [ ] Given git (or any blocking port) is slow, then no event handler blocks an async runtime worker; every subscriber's work runs on the blocking pool. (T5, T26–T30)
- [x] Given the app quits or fails at setup, then the last log lines are on disk. (T6)
- [x] Given the providers infrastructure tests run as 6 parallel binaries × 8 rounds, then none fails. (T7)
- [x] Given the assistant's progress subscription failed once, when a new assist starts, then it subscribes again and shows progress. (T8)
- [x] Given the artifacts watch failed, when the user presses Try again, then the watch is retried and live updates resume. (T9)
- [x] Given the plans index, when a plan is selected, then the session working on it is activated, else the plan's documents open. (T10)
- [x] Given a shortcut is rebound, then every tooltip shows the new binding without reopening the view, and an unbound action shows its label only. (T11)
- [ ] Given the Rust workspace, then the adopted clippy lint set passes with `-D warnings`, and `#[allow]` without a reason is rejected. (T14)
- [ ] Given the Rust workspace, then one implementation each remains of: the bounded child-process runner, the event-subscription loop, the notify debounce thread, the periodic job thread, the capped text read, the command error shape, and the test scratch-dir / `eventually` / isolated-git helpers. (T15–T24, T26–T30, T36, T40, T44)
- [ ] Given any module error caused by I/O, storage, a process or a PTY, then its cause chain (`Error::source`) reaches the logged command failure. (T31–T34)
- [ ] Given a new module, then the composition root needs one entry in one ordered module list for build, start, page reload and shutdown. (T55, T56)
- [ ] Given the Rust arch tests, then they also enforce: tests only in domain, repository ports in domain, sublayer naming, application OS I/O only through ports, cross-module adapters only in `module_*` services, and the composition root. (T58, T59)
- [ ] Given the UI, then `architecture.test.ts` runs strict (empty baseline): no feature cycle, no deep cross-feature import, design-system levels and purity, `shared` knows no feature, value imports of bindings/Tauri only in adapters; and the 8-line duplicate scan has an empty baseline. (T64, T103)
- [ ] Given the tracked files, then there are no milestone scaffolding markers, no `.CHANGELOG/` references in code comments, and no real tracker ids. (T18, T25, T60)
- [ ] Given the docs (TECHNICAL.md, architecture-guide, module-guide, arch-check, agent definitions), then they match the code. (T20, T63, T103)
- [ ] Gate green after every task (skill `arch-check`).

## Tasks

### Phase A — real bugs

- [x] T1 Save editor files atomically — agent: rust-feature-builder · M · R3-05
  - Scope: `crates/files/src/infrastructure/services/ignore_file_system.rs`; `crates/files/tests/infrastructure/`.
  - Do: write the new content to a sibling temp file in the same directory, `fsync` it, copy the original's permissions, then `rename` over the target (and `fsync` the directory). A symlinked path writes beside the resolved target, so the link stays a link. Keep the version guard semantics (stale version refused before anything is written). Check that the Files watcher still reports the saved file as modified (rename-over must not look like delete + unrelated create to the editor).
  - Done when: a failing save leaves the original bytes intact; mode and symlink preserved; editor reload-on-change still fires once; gate green.
  - Tests: see tests.md T1. Depends on: —. Parallel: wave A1, no shared files.

- [x] T2 Stop holding the language lifecycle lock across locate and spawn — agent: rust-feature-builder · M · R3-02, R3-04, R7-07
  - Scope: `crates/language/src/application/handlers/open_language_document_handler.rs`, `crates/language/src/infrastructure/services/stdio_language_server_launcher.rs`, `crates/language/tests/`.
  - Do: under the `lifecycle` lock only look up or reserve the `ServerKey` (a "starting" marker); run `locator.locate` and `launcher.start` outside it; re-lock to register, re-checking for a concurrent start (a second open for the same key joins the first, it never launches twice). In the launcher, bind `lock(&self.servers).remove(&id)` to a `let` before calling `end(..)` so the guard is dropped first.
  - Done when: `send/connect/close/stop_language_server` for server B return while server A's locate is blocked; two concurrent opens of one key launch one process; gate green.
  - Tests: tests.md T2. Depends on: —. Parallel: wave A1.

- [x] T3 Make run restart race-free and pick ports outside the registry lock — agent: rust-feature-builder · M · R2-01, R2-04
  - Scope: `crates/runs/src/application/handlers/{restart_run_handler,start_run_handler}.rs`, `crates/runs/src/application/services/run_launcher.rs`, `crates/runs/src/domain/model/` (run state), `crates/runs/src/presentation/event_handlers/on_terminal_exited.rs`, `crates/runs/tests/application/`.
  - Do: add a `Restarting` state (named predicates on the run) set in phase 1 under the lock; phase 2 re-reads the run and bails if its terminal is not the one it stopped; Start and Restart refuse while a restart is in flight. `StartRun` chooses the port (including `wait_until_free`) before taking the registry lock, as restart already does, and re-validates it under the lock. `OnTerminalExited` runs its handler through `spawn_blocking`.
  - Done when: concurrent double restart → one spawned terminal, the other call refused; Start during restart refused; a Start waiting for a port does not block `list runs`; gate green.
  - Tests: tests.md T3. Depends on: —. Parallel: wave A1 (T13 also edits `crates/runs`, different files: `fs_preview_files.rs` only).

- [x] T4 Forget exited terminals and tear PTYs down outside the lock — agent: rust-feature-builder · S · R1-08, R1-15, R7-07
  - Scope: `crates/terminals/src/application/services/{terminal_exit_recorder,terminal_output_counters}.rs`, `crates/terminals/src/infrastructure/services/portable_pty_host.rs` (:134, :227), `crates/terminals/tests/`.
  - Do: after publishing `TerminalExited`, remove the terminal record and forget its output counter. In `portable_pty_host`, remove the entry in its own `let` statement, drop the guard, then `end_session`/`abandon`.
  - Done when: after spawn + exit the repository and counters are empty; gate green.
  - Tests: tests.md T4. Depends on: —. Parallel: wave A1.

- [x] T5 Locate git outside the followed-roots lock — agent: rust-feature-builder · S · R3-03
  - Scope: `crates/changes/src/application/handlers/follow_changes_handler.rs`, `crates/changes/src/presentation/event_handlers/on_files_changed.rs`, `crates/changes/tests/`.
  - Do: run `git.locate` before taking `followed`, re-check under the lock; dispatch `NoteWorkingTreeChange` through `spawn_blocking`.
  - Done when: a blocked `git.locate` for root A does not delay a working-tree note for root B; gate green.
  - Tests: tests.md T5. Depends on: —. Parallel: wave A1.

- [x] T6 Flush the log on exit and on setup failure — agent: rust-feature-builder · S · R3-01
  - Scope: `tauri/src/lib.rs` (:160, :187), `tauri/src/main.rs`.
  - Do: use `app.run_return(..)` and return its exit code through `run()` to `main` (which exits after the log guard drops); replace `process::exit(1)` in setup with an error returned from `setup`; remove the dead `Ok(())`.
  - Done when: the `WorkerGuard` is dropped on every exit path; `main`'s error log is written; gate green.
  - Tests: tests.md T6. Depends on: —. Parallel: wave A1.

- [x] T7 Deflake the stale-socket hook listener test — agent: rust-feature-builder · S · R7-06
  - Scope: `crates/providers/tests/infrastructure/hook_listener.rs` (:167-177).
  - Do: create the stale socket so no inherited fd can keep it accepting: after dropping the listener, poll until `UnixStream::connect` is refused (≤ 2 s) before `start`, or create the socket file without ever listening, whichever the app's `clear_stale_socket` treats as stale.
  - Done when: 6 parallel `providers` infrastructure binaries × 8 rounds → 0 failures (record the command and result in the task notes); gate green.
  - Tests: tests.md T7. Depends on: —. Parallel: wave A1.

- [x] T8 Let the assistant re-subscribe after a failed listen and bound its early buffer — agent: ui-feature-builder · S · R5-03
  - Scope: `ui/assist/store/assistStore.ts` (+ its test).
  - Do: clear the cached `ensureListening` promise when it rejects; drop `early` events of a request id once its `startAssist` settles (resolve or reject); cap the buffer.
  - Done when: after one rejected listen the next assist receives progress; no buffered events remain after settle; gate green.
  - Tests: tests.md T8. Depends on: —. Parallel: wave A1.

- [x] T9 Retry the artifacts watch after a failure — agent: ui-feature-builder · S · R5-07
  - Scope: `ui/workflows/store/artifactsStore.ts` (+ test).
  - Do: set `watchedKey` only after `watchArtifacts` succeeds (or reset it in the `catch`), so Try again and later refreshes retry; `watchFailed` clears on success.
  - Done when: watch fails → Try again → watch called again → live updates resume; gate green.
  - Tests: tests.md T9. Depends on: —. Parallel: wave A1.

- [x] T10 Make plans-index rows jump to their session or open their documents — agent: ui-feature-builder · M · R5-04
  - Scope: `ui/workflows/components/PlansIndexDialog.tsx`, `ui/workflows/store/plansIndexStore.ts`, workflows i18n, tests.
  - Do: each `PlanItem` becomes a button (keyboard and screen-reader reachable). If a live session works in the plan's worktree/branch, activate it through the existing `showSession` use case and close the dialog; otherwise open the plan's documents as document panes. If the plan entry lacks the worktree/branch, stop and report (needs a backend task).
  - Done when: TECHNICAL §5 behaviour holds for both cases; gate green.
  - Tests: tests.md T10. Depends on: —. Parallel: wave A1.

- [x] T11 Make shortcut tooltips follow rebinding — agent: ui-feature-builder · S · R4-11, R4-10
  - Scope: `ui/shared/shortcuts/` (new `useShortcutTitle`), `ui/changes/components/DiffView.tsx`, `ui/files/components/FileTree.tsx`, `ui/files/components/markdown/MarkdownViewer.tsx`, the eight `"{{label}} ({{keys}})"` keys in runs, changes, shared, assist, resources, reviews and inbox catalogs.
  - Do: add `useShortcutTitle(label, id)` built on the subscribing `useShortcutHint`; one shared key that renders the label alone when the action is unbound; replace the 8 keys and the 2 template literals.
  - Done when: rebinding updates tooltips live; unbound shows no "()" ; gate green.
  - Tests: tests.md T11. Depends on: —. Parallel: wave A1 (T12 waits: both touch `ui/runs`).

- [x] T12 Fix three small UI correctness bugs — agent: ui-feature-builder · S · R5-31, R5-32, R4-31 (added beyond the listed bugs)
  - Scope: `ui/pulls/components/PullRequestSection.tsx`, `ui/agents/components/SubagentsPanel.tsx`, `ui/runs/components/RunSettingsPage.tsx`.
  - Do: key checks on name + url (index as tiebreak); with no session root, use `null` and disable file links instead of resolving against `/`; store the problem/error kind in state and translate at render.
  - Done when: duplicate check names render without key warnings; no links resolve to `/`; switching language updates RunSettingsPage messages; gate green.
  - Tests: tests.md T12. Depends on: T11. Parallel: wave A2.

- [x] T13 Fix five small Rust correctness bugs — agent: rust-feature-builder · M · R2-20, R2-32, R3-29, R2-17, R2-28 (added beyond the listed bugs)
  - Scope: `crates/resources/src/application/{handlers/sample_resource_usage_handler.rs,services/usage_watch.rs}`; `crates/runs/src/infrastructure/services/fs_preview_files.rs`; `crates/settings/src/{domain/repositories,infrastructure/repositories,application/services/app_settings_store.rs}`; `crates/assist/src/infrastructure/services/cli_process.rs` (:139-148); `crates/catalog/src/application/{handlers,services/listed_paths.rs}`.
  - Do: `UsageWatch::take_due(now) -> Option<SampleDetail>` decides atomically and `sampled` records against the same generation; prune preview snapshots older than 7 days at startup; `SettingsRepository::save_all` writes a multi-section save in one transaction; when the supervisor thread fails to spawn, `killpg` and `wait` the child; `UnwatchCatalog` drops the root's `ListedPaths` entry.
  - Done when: each has a test; gate green.
  - Tests: tests.md T13. Depends on: —. Parallel: wave A1 (`crates/runs` shared with T3, different files).

### Phase B — Rust: shared building blocks, dedup, async, errors, wiring, lints, arch tests, docs

- [x] T14 Adopt the clippy lint set — agent: rust-feature-builder · M · R1-32, R3-25, R7-08, R7-09, R7-34, R2-31, R1-31
  - Scope: root `Cargo.toml` `[workspace.lints]`, `clippy.toml`, fixes in every crate and app.
  - Do: enable the set in feature.md "Lint set" (unwrap_used deny; expect_used, panic and the high-signal pedantic/nursery lints warn; `allow_attributes_without_reason`; rustc `unused_qualifications`). Fix every hit. Convert `#[allow]` to `#[expect(.., reason = "..")]`; give the 4 production `expect`s a reason. If clippy flags helpers in `tests/` despite `allow-*-in-tests`, put one crate-level `#![expect(.., reason)]` in each `tests/<layer>/main.rs`. Remaining `too_many_lines` sites get `#[expect]` naming the task that splits them (T17, T53, T56). Sweep R1-31 idioms (`try_wait` error kind, `retain`, `entry`, redundant `continue`, `for` over `for_each`).
  - Done when: `cargo clippy --workspace --all-targets -- -D warnings` green with the set; gate green; no behaviour change.
  - Tests: tests.md T14. Depends on: phase A merged. Parallel: none — wave B1 runs alone (touches every crate).

- [x] T15 Add the shared concurrency kit — agent: rust-feature-builder · M · R1-01, R1-02, R2-06, R3-12, R1-17, R1-30, R1-13, R3-09
  - Scope: `crates/shared/src/` only (new `events` helpers, `jobs/`, `sync/`, `time/` additions, `debounce/`).
  - Do: (1) `EventSubscription` helper `spawn_subscriber(name, on_event, on_lag)`: loops `recv`, `EventBusLagged` → `on_lag` (default: warn with the name), closed → stop; `on_event` runs on the blocking pool so handlers may block. (2) `recv_burst(max_wait)` coalescing. (3) `PeriodicJob` (named thread, first run immediate or after the interval, stop channel, join on drop). (4) `MutexExt::lock_unpoisoned`. (5) `Timestamp::saturating_duration_since`, `from_system_time`, `as_ui_millis() -> f64` (the one epoch-ms → f64 cast). (6) `Debouncer<T>` (input sender; quiet window + max delay; emits coalesced batches on a named thread; stoppable; durations injectable). No adoption here.
  - Done when: each helper has unit tests; gate green.
  - Tests: tests.md T15. Depends on: T14. Parallel: wave B2 with T16–T20, T25 (only T15 touches `crates/shared`).

- [x] T16 Create the process kernel crate and move changes, pulls and providers onto it — agent: rust-feature-builder · M · R2-02, R3-08, R7-10, R3-32, R1-24
  - Scope: new `crates/process`; `crates/arch-tests/src/crate_kind.rs` + new rule file; `crates/changes/src/infrastructure/services/{git_cli,cli_git}.rs`, `crates/pulls/src/infrastructure/services/gh_cli.rs`, `crates/providers/src/infrastructure/services/path_binary_locator.rs`; root `Cargo.toml` members.
  - Do: `process` is an infrastructure kernel like `storage` (no layers; may use `std::process`/`nix`). It offers `resolve_on_path(program, &dyn ProcessEnvironment)`, `BoundedCommand` (own process group, pipe drains on threads, deadline, `killpg` + reap, the git repository env overrides) and `ProcessGroupChild` for long-lived children. Arch tests: class `ProcessKernel`, `domain-is-pure` forbids it, new rule `process-only-in-infrastructure`. Migrate the three adapters, keeping each adapter's timeouts; `cli_git` labels errors with `subcommand(args)` (no `args[0]` index); the locator rejects non-UTF-8 program paths explicitly instead of a lossy string.
  - Done when: no `process_group(0)`/`killpg`/`wait_until` copy remains in those three crates; gate green.
  - Tests: tests.md T16. Depends on: T14. Parallel: wave B2. Shared files: root `Cargo.toml`/`Cargo.lock` and `crate_kind.rs` with T18 (one-line, trivial rebase).

- [x] T17 Rework the storage bridge and share the write gate — agent: rust-feature-builder · M · R1-06, R3-21, R2-26, R2-25, R1-23
  - Scope: `crates/storage/src/` and tests; every `crates/*/src/infrastructure/repositories/*.rs` (rename + write gate only).
  - Do: rename `storage::run_blocking` → `block_on_storage`; send `'static` futures to the bridge runtime and wait on a channel (no OS thread per call, safe inside `spawn_blocking`); cross-reference `shared::run_blocking` in both docs. Add `WriteGate` (writable probe + `ensure()`) and `classify(&sqlx::Error) -> StorageFailure`, and replace every repository's hand-rolled `writable`/`ensure_writable`/`storage_error`. Split `Database::startup` into open / version check / backup-rotate / migrate steps with one Open-error helper; make `failed`/`unavailable` sync.
  - Done when: no `storage::run_blocking` and no local write-gate copy; gate green.
  - Tests: tests.md T17. Depends on: T14. Parallel: wave B2 (touches only repository files outside `crates/storage`; T16 touches `infrastructure/services`, T18 `tests/`).

- [x] T18 Create the test-support crate and move the core crates' tests onto it — agent: rust-feature-builder · M · R1-26, R2-15, R7-11, R7-12, R7-03 (Rust test files)
  - Scope: new `crates/test-support` (dev-only, `publish = false`); `crates/arch-tests/src/crate_kind.rs` (class `TestSupport`, not scanned); workspace dev-dependency `tempfile`; `tests/` of sessions, terminals, providers, agents, inbox, settings, projects.
  - Do: provide `scratch_dir()` (tempfile), `eventually(timeout, f)`, `isolated_git(dir)` (sets `GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1`, removes `GIT_DIR`/`GIT_WORK_TREE`/`GIT_INDEX_FILE`, fixed author), `open_migrated_database(dir)`, a recording bus and clock helpers. Replace the hand-rolled copies in those crates; replace `#[path]` + blanket `#[allow(dead_code)]` with targeted `#[expect(dead_code, reason)]`. While in `crates/projects/tests/{application/project_worktrees.rs,infrastructure/git_worktrees.rs}` and `crates/sessions/tests/infrastructure/sqlite_sessions.rs`, replace the real tracker ids with synthetic `ABC-123` / `ABC-1`.
  - Done when: no ScratchDir/eventually/open_database/git helper copies in those crates; gate green.
  - Tests: tests.md T18. Depends on: T14. Parallel: wave B2.

- [x] T19 Regenerate bindings headless and add root scripts — agent: rust-feature-builder · S · R7-05, R7-35, R7-27, R7-38 (dev profile only)
  - Scope: `tauri/tests/bindings.rs`, root `package.json` (new, private), `apps/desktop/ui/package.json`, root `Cargo.toml`.
  - Do: the bindings test writes to `bindings_path()` when `AISIDE_UPDATE_BINDINGS=1` and its stale message names that command; root scripts `bindings`, `gate` (the six arch-check steps), `dev`; UI `"test": "vitest run"` + `"test:watch": "vitest"`; `dirs = "7"`; `[profile.dev] debug = "line-tables-only"`.
  - Done when: `pnpm bindings` regenerates a byte-identical `bindings.ts`; `pnpm gate` runs the gate; one `dirs` version of ours in `Cargo.lock`; gate green.
  - Tests: tests.md T19. Depends on: T14. Parallel: wave B2 (root `Cargo.toml` shared with T16/T18, trivial).

- [x] T20 Fix the agent and skill definitions — agent: rust-feature-builder · S · R7-22, R7-23, R7-25, R7-05 (skill text)
  - Scope: `.claude/agents/*.md`, `.claude/skills/*/SKILL.md`, TECHNICAL §7.2.
  - Do: add `Skill` to arch-reviewer's tools; drop the "builders run with `isolation: worktree`" claim and inline the worktree steps execute-plan needs (it must not depend on a skill outside the repo); English trigger phrases in skill descriptions; create-plan no longer says "M0…M6"; arch-check and module-guide regenerate bindings with `pnpm bindings`.
  - Done when: definitions are consistent with the repo; gate green (docs only).
  - Tests: tests.md T20. Depends on: T19 merged or in the same wave (it documents `pnpm bindings`). Parallel: wave B2.

- [x] T21 Add one command-error shape, reported once at the command boundary — agent: rust-feature-builder · M · R1-12, R3-11, R2-24
  - Scope: `crates/shared/src/commands/`; pilot: `crates/resources/src/presentation/commands/`.
  - Do: `shared::command_error!(XCommandError, XFailureKind)` expands to today's `{ kind, message }` struct (Serialize + specta Type + Display), `new(kind, message)` and `From<SharedError>`. `From<ModuleError>` becomes a pure mapping (no logging); `report_command_failure` runs once at the command boundary (a `#[track_caller]` helper the command calls on its result). Convert resources as the pilot.
  - Done when: `bindings.ts` is byte-identical; a failed pilot command logs exactly once; gate green.
  - Tests: tests.md T21. Depends on: T15. Parallel: wave B3 with T22–T24 (only T21 touches `crates/shared` and resources `src`).

- [x] T22 Move assist, language and the login-shell probe onto the process kernel — agent: rust-feature-builder · M · R2-02, R3-08, R7-10, R2-17, R2-30, R3-19 (runner copy)
  - Scope: `crates/assist/src/infrastructure/services/cli_process.rs`, `crates/assist/src/application/services/assist_runs.rs`, `crates/language/src/infrastructure/services/process_group.rs`, `tauri/src/login_shell_environment.rs`.
  - Do: replace the three runner copies with `process`; keep "kill the group and reap when the supervisor cannot start" inside the kernel; move `relative_to` to assist `infrastructure/mappers`; replace `wait_until_none_running` polling with a `Condvar`.
  - Done when: no runner copy remains anywhere (grep `killpg`, `process_group(0)` outside `crates/process`); gate green.
  - Tests: tests.md T22. Depends on: T16. Parallel: wave B3.

- [x] T23 Move the runs, workflows, catalog, assist, reviews and resources tests onto test-support — agent: rust-feature-builder · M · R2-15, R7-11, R7-12, R2-13, R2-33 (test glue)
  - Scope: `tests/` of those six crates; new `crates/workflows/tests/fixtures/`.
  - Do: same replacement as T18; the reviews git helper uses `isolated_git`; the workflows dogfood test reads a fixture under `tests/fixtures/` instead of the repo's own `.aiside/workflow.toml` and `.CHANGELOG/`; `#[allow(dead_code)]` → `#[expect(.., reason)]`.
  - Done when: no copies remain in those crates; no test reads repository planning files; gate green.
  - Tests: tests.md T23. Depends on: T18. Parallel: wave B3 (T22 touches assist `src`, not `tests`).

- [x] T24 Move the changes, pulls, files, language, storage and desktop tests onto test-support — agent: rust-feature-builder · M · R3-27, R7-11, R7-12
  - Scope: `tests/` of those crates; `crates/changes/src/lib.rs` (fakes export); `tauri/tests/{open_work_roots,watchers_shutdown}.rs`.
  - Do: export changes' port fakes (`FakeGit`, …) behind a `test-support` cargo feature and use them from pulls; storage `tests/support` uses `open_migrated_database`; the desktop git helpers use `isolated_git`.
  - Done when: one `FakeGit`; no helper copies remain; gate green.
  - Tests: tests.md T24. Depends on: T18, T17. Parallel: wave B3.

- [x] T25 Replace real tracker ids in docs and UI files — agent: ui-feature-builder · S · R7-03 (tree, non-Rust files)
  - Scope: `docs/TECHNICAL.md:218`, `ui/worktrees.test.tsx` (:709, :715, :728, :763, :806, :809), `ui/sessions/components/locationOrigin.ts:41`.
  - Do: use synthetic `ABC-123` / `ABC-1`, keeping the tests' meaning. (History rewrite is the publishing step's.)
  - Done when: the orchestrator's grep for the real prefix finds nothing in tracked files (with T18); gate green.
  - Tests: tests.md T25. Depends on: —. Parallel: wave B2 (no Rust files).

- [x] T26 Move sessions and terminals entry points onto the shared helpers — agent: rust-feature-builder · M · R1-01, R1-02, R1-11, R1-12, R1-13, R1-17, R1-30
  - Scope: `crates/{sessions,terminals}/src/presentation/**`, `crates/sessions/src/infrastructure/{jobs,services/provider_session_activity_feed.rs}`, local `lock()` helpers in both crates, `Timestamp` math sites (`session.rs:1040`, `session_location_handler.rs:35`), the event-handler start calls in `tauri/src/lib.rs` (own lines only).
  - Do: event handlers, gateways and the activity feed on `spawn_subscriber` (blocking work off the async workers); commands on `shared::run_blocking` + `command_error!`; the two sessions jobs on `PeriodicJob` (stoppable); `lock_unpoisoned`; `Timestamp` helpers; session views use one UI time encoding without changing the generated TypeScript.
  - Done when: no `spawn_blocking(` in presentation commands, no hand-written `recv` loop, no local lock helper in these crates; `bindings.ts` unchanged; gate green.
  - Tests: tests.md T26–T30. Depends on: T15, T17, T21. Parallel: wave B4 with T27–T30 (disjoint crates; each edits only its own lines in `tauri/src/lib.rs`).

- [x] T27 Move providers, agents and inbox entry points onto the shared helpers — agent: rust-feature-builder · M · R1-01, R1-02, R1-11, R1-12, R1-13, R1-17, R1-20, R1-30
  - Scope: `crates/{providers,agents,inbox}/src/presentation/**`, `crates/agents/src/infrastructure/jobs/stall_detection_job.rs`, `crates/agents/src/application/services/agent_runs.rs`, `crates/agents/src/infrastructure/services/jsonl_agent_transcript_reader.rs`, lock helpers, `Timestamp` sites (`agent_run.rs:387`, `running_tool_view.rs:29`, `pending_request_view.rs:71`, `codex_rollout_locator.rs:175`).
  - Do: as T26; `stall_detection_job` on `PeriodicJob`; `AgentRuns::record`/`review` resolve the subagent meta file and transcript mtimes before taking the module lock, then apply under it.
  - Done when: as T26; hooks for other sessions are not delayed by a slow transcript stat; gate green.
  - Tests: tests.md T26–T30. Depends on: T15, T17, T21. Parallel: wave B4.

- [x] T28 Move runs, workflows and catalog entry points onto the shared helpers — agent: rust-feature-builder · M · R2-06, R1-11, R1-30, R1-12
  - Scope: `crates/{runs,workflows,catalog}/src/presentation/**`, lock helpers in these crates.
  - Do: as T26 (runs' `OnTerminalExited` keeps its blocking dispatch through the helper).
  - Done when: as T26; gate green.
  - Tests: tests.md T26–T30. Depends on: T15, T17, T21. Parallel: wave B4.

- [x] T29 Move assist, resources, reviews and pulls entry points onto the shared helpers — agent: rust-feature-builder · M · R2-06, R2-21, R2-23, R3-10, R3-12, R1-30
  - Scope: `crates/{assist,resources,reviews,pulls}/src/presentation/**`, `crates/resources/src/infrastructure/jobs/resource_sampling_job.rs`, lock helpers.
  - Do: as T26; `start_assist`/`resource_usage` use the one-line `run_blocking` form; the sampling job on `PeriodicJob` (deterministic stop, no stored unjoined handle); pulls' two burst-coalescing loops on `recv_burst`.
  - Done when: as T26; gate green.
  - Tests: tests.md T26–T30. Depends on: T15, T17, T21. Parallel: wave B4.

- [x] T30 Move settings, changes, projects, files and language entry points onto the shared helpers — agent: rust-feature-builder · M · R3-10, R3-11, R3-12, R1-30
  - Scope: `crates/{settings,changes,projects,files,language}/src/presentation/**`, lock helpers.
  - Do: as T26 (28 commands drop their per-command "task failed" strings).
  - Done when: as T26; gate green.
  - Tests: tests.md T26–T30. Depends on: T15, T17, T21. Parallel: wave B4.

- [x] T31 Keep error causes in sessions and terminals — agent: rust-feature-builder · M · R1-14
  - Scope: `crates/{sessions,terminals}/src/**/types/*_error.rs`, infrastructure adapters and mappers of both (`session_row.rs` `into_session`).
  - Do: infrastructure-level `thiserror` enums with `#[source]` (storage, PTY, stop/input, worktree), mapped once at the port boundary; the domain enum carries no stringified I/O; mappers return typed errors, not `String`; not-found variants carry typed ids.
  - Done when: a fake-port failure's `source()` chain reaches the logged command failure; gate green.
  - Tests: tests.md T31–T34. Depends on: T26. Parallel: wave B5 with T32–T36.

- [x] T32 Keep error causes in providers, agents and inbox — agent: rust-feature-builder · M · R1-14
  - Scope: `crates/{providers,agents,inbox}/src/**` error enums, `claude_hook_mapper.rs`, adapters.
  - Do: as T31 (`WatchFailed` and hook mapping errors keep their source).
  - Done when: as T31. Tests: tests.md T31–T34. Depends on: T27. Parallel: wave B5.

- [x] T33 Keep error causes and typed ids in runs and workflows — agent: rust-feature-builder · M · R2-11
  - Scope: `crates/runs/src/domain/types/run_error.rs`, `crates/workflows/src/**/workflow_error.rs`, adapters.
  - Do: variants carry `#[source]` (`TerminalError`, `StorageFailure`; behind `Arc` where `Clone` is needed) and typed ids (`RunNotFound(RunId)`); the ~40 `error.to_string()` conversions go; the `Serialize` mapping stays in presentation.
  - Done when: as T31. Tests: tests.md T31–T34. Depends on: T28. Parallel: wave B5.

- [x] T34 Keep error causes in catalog, assist and resources — agent: rust-feature-builder · M · R2-11
  - Scope: `catalog_error`, `assist_error`, `resource_error` and adapters.
  - Do: as T33. Done when: as T31. Tests: tests.md T31–T34. Depends on: T28, T29. Parallel: wave B5.

- [x] T35 Move the setting store to application and share settings by Arc — agent: rust-feature-builder · S · R3-16, R3-28
  - Scope: `crates/settings/src/{domain/services/setting_store.rs → application/services/}`, `app_settings_store.rs`; one-line reader updates in other modules' `module_settings` adapters.
  - Do: `SettingStore` becomes an application service (the domain keeps `SettingDefinition::upgrade`); `AppSettingsStore` caches `Arc<AppSettings>` and `read()` returns an `Arc` clone.
  - Done when: no deep clone per read; gate green.
  - Tests: tests.md T35. Depends on: T30. Parallel: wave B6 with T37–T39 (its reader updates touch `module_settings` adapters no other B6 task edits).

- [x] T36 Use one debouncer in the changes, projects and files watchers — agent: rust-feature-builder · M · R3-09, R7-42
  - Scope: `crates/changes/.../notify_git_state_watcher.rs`, `crates/projects/.../notify_worktree_watcher.rs`, `crates/files/.../notify_file_watcher.rs`, their wiring (window constants), their tests.
  - Do: replace the three debounce threads with `shared::Debouncer`; keep today's windows in production; wiring lets tests pass short windows so `changes_refresh` and similar tests stop waiting 2–3 s.
  - Done when: one debounce implementation; slowest changes tests under 0.5 s; gate green.
  - Tests: tests.md T36. Depends on: T15, T30. Parallel: wave B5.

- [x] T37 Extract the session's activity tracking value object — agent: rust-feature-builder · M · R1-03 (part 1)
  - Scope: `crates/sessions/src/domain/model/session.rs` (+ new `activity_tracking.rs`), callers in sessions.
  - Do: `ActivityTracking` (reports_activity, last report at/order, output bytes, last output at) with its own constructor, rules and tests; `Session` delegates.
  - Done when: the three constructors no longer list those fields; gate green.
  - Tests: tests.md T37. Depends on: T31. Parallel: wave B6.

- [x] T38 Make run registry atomicity compiler-checked and dedupe stop/start — agent: rust-feature-builder · M · R2-07, R2-19, R7-32 (runs)
  - Scope: `crates/runs/src/application/services/{run_registry,previews,run_launcher}.rs`, runs handlers.
  - Do: `registry.change(|tx| …)` and `previews.change(|tx| …)` where only `tx` exposes find/save (remove the side `Mutex<()>` convention); `RunLauncher::stop(&mut Run)` (kill + warn) used by stop, stop-all and restart; start/restart shared logic in an application service.
  - Done when: no handler can save without the guard; gate green.
  - Tests: tests.md T38. Depends on: T33. Parallel: wave B6.

- [x] T39 Split the workflow resolver — agent: rust-feature-builder · M · R2-08
  - Scope: `crates/workflows/src/application/services/workflow_resolver.rs`, `list_plans_across_worktrees_handler.rs`, callers.
  - Do: `EffectiveProfile`, `TicketResolver`, `FeatureResolver` services; `resolve` takes a `ResolveRequest`; merge `EffectiveWorkflow`/`EffectiveText` if equivalent; one worktree-listing method with one fallback rule that logs its error.
  - Done when: gate green; behaviour unchanged.
  - Tests: tests.md T39. Depends on: T33. Parallel: wave B6.

- [x] T40 Add capped reads and visible entries to the Files contract — agent: rust-feature-builder · M · R2-05, R2-28 (header read), R7-13
  - Scope: `crates/files` (contract + `ignore_matchers.rs`); `crates/runs/.../fs_run_source_files.rs`, `crates/catalog/.../fs_catalog_sources.rs` + `catalog_loader.rs`, `crates/workflows/.../module_artifact_files.rs`, `crates/assist/.../module_project_files.rs`, those crates' wiring.
  - Do: `FileSystem::read_text_capped(root, rel, max)` reading through `File::take(max + 1)` and `visible_entries(dir)`; runs and catalog stop using `std::fs` directly; catalog lists definitions from the frontmatter header only (stop after the closing `---`, capped); `ignore_matchers` gets HOME/XDG through `ProcessEnvironment` (tests use `FixedProcessEnvironment`).
  - Done when: one capped-read implementation; files tests do not read the contributor's git config; gate green.
  - Tests: tests.md T40. Depends on: T36, T33, T34. Parallel: wave B7 with T41–T43 (only T40 edits those adapters and wiring files).

- [x] T41 Extract the session's placement value object — agent: rust-feature-builder · M · R1-03 (part 2)
  - Scope: `crates/sessions/src/domain/model/session.rs` (+ `session_placement.rs`), callers.
  - Do: `SessionPlacement` (reported cwd, active worktree, location source, located at); `create`/`from_previous_run`/`from_set_entry` shrink to a few lines.
  - Done when: `Session` production code is clearly smaller and has no loose tracking fields; gate green.
  - Tests: tests.md T41. Depends on: T37. Parallel: wave B7.

- [x] T42 Move run detection to the domain and stop memmoving output — agent: rust-feature-builder · M · R2-16, R2-18, R2-30 (runs)
  - Scope: `crates/runs/src/application/services/{run_detection,run_outputs,run_launcher}.rs`, `crates/runs/src/domain/services/workspace_detector.rs`.
  - Do: the workspace-packages walk moves into `WorkspaceDetector` taking `subdirs`/`exists` lookups as closures, unit-tested inline; run output in a `VecDeque<u8>` (contiguous only on attach); replace the 10–50 ms polling waits with a channel or `Condvar`.
  - Done when: gate green; a chatty-output test shows no per-chunk 512 KiB copy (bounded work per chunk).
  - Tests: tests.md T42. Depends on: T38. Parallel: wave B7 (not `fs_run_source_files.rs` or runs wiring, owned by T40).

- [x] T43 Put artifact rules in the workflows domain and dedupe its handlers — agent: rust-feature-builder · M · R2-09, R2-29, R7-32 (workflows)
  - Scope: `crates/workflows/src/domain/model/{artifact_target,worktree}.rs`, `read_task_list_handler.rs`, `artifact_lister.rs`, `list_plans_across_worktrees_handler.rs`, `workflow_profile_draft.rs`, `save_workflow_profile_handler.rs`, `set_workflow_off_handler.rs`.
  - Do: `ArtifactTarget::covers(&str)`, `select(Option<RelativeArtifactPath>) -> Result<…>`, `Worktree::feature_name()` with inline unit tests; handlers only orchestrate. Split `WorkflowProfileView` (mapper) from the draft (command); `WorkflowProfile::parse` returns the document it built (TOML parsed once). Shared save/off logic in an application service.
  - Done when: gate green.
  - Tests: tests.md T43. Depends on: T39. Parallel: wave B7.

- [x] T44 Add a multiplexed entry watcher to the Files contract — agent: rust-feature-builder · M · R2-03
  - Scope: `crates/files` contract; `crates/workflows/.../module_artifact_watcher.rs`, `crates/catalog/.../module_catalog_watcher.rs`, their wiring.
  - Do: subscribe roots with entries and receive root-relative `/` paths; one watch per canonical root; listeners called without holding the lock; both modules keep only their scope logic.
  - Done when: one adapter instead of two near-copies; gate green.
  - Tests: tests.md T44. Depends on: T40. Parallel: wave B8 with T45, T46.

- [x] T45 Persist sessions with owned records and stop cloning on the output poll — agent: rust-feature-builder · M · R1-05, R1-09, R1-25, R1-24 (sessions)
  - Scope: `crates/sessions/src/infrastructure/{mappers/session_row.rs,mappers/session_set_row.rs,repositories/sqlite_session_repository.rs,services/module_session_terminals.rs}`, `track_session_output_handler.rs`, `session.rs` (change-reporting methods).
  - Do: entity methods report whether persisted state changed; repository `update(id, FnOnce(&mut Session))`; the output poll stops cloning, sorting and deep-comparing. Persist launch options as a versioned record owned by sessions infrastructure (not the providers UI view) with a golden JSON round-trip test, legacy rows still read; `LaunchFailure` as a private serde DTO with the legacy fallback; paths stay `PathBuf` internally and non-UTF-8 is rejected explicitly at the storage edge.
  - Done when: stored JSON golden test passes, old rows load; gate green.
  - Tests: tests.md T45. Depends on: T41. Parallel: wave B8.

- [x] T46 Share the relative-path and worktree-path value objects — agent: rust-feature-builder · M · R2-10
  - Scope: `crates/shared` (new value objects); `crates/runs/src/domain/model/relative_dir.rs`, `crates/runs/src/application/validations/worktree_path.rs`, `crates/workflows/src/domain/model/relative_artifact_path.rs`, `crates/reviews/.../worktree_path.rs`, `crates/catalog/.../absolute_path.rs`.
  - Do: `RelativePath` (never leaves its root) and `AbsoluteDir`/`WorktreePath` with one normalization rule (`.` handling and control characters decided once, documented); each module maps the shared error into its own.
  - Done when: one worktree keys the same in every module; gate green.
  - Tests: tests.md T46. Depends on: T42, T43. Parallel: wave B8.

- [x] T47 Use one session id across modules — agent: rust-feature-builder · M · R1-04, R1-28 (stale placeholder docs)
  - Scope: `crates/shared/src/ids/`; sessions, terminals (`session_ref.rs`), providers (`session_ref.rs`), agents, inbox; `module_session_terminals.rs:72`, `on_terminal_exited.rs:22`.
  - Do: a session-id marker in `shared`; internal cross-module commands and queries take typed ids, not `String`; remove the `to_string()/parse()` bridges and the "placeholder" docs. The UI keeps string ids (bindings unchanged).
  - Done when: one `SessionId` type; gate green.
  - Tests: tests.md T47. Depends on: T45, T32. Parallel: wave B9 with T48.

- [x] T48 Replace unit-struct namespaces with free functions — agent: rust-feature-builder · M · R2-27, R3-31
  - Scope: runs `run_detector`, `workspace_detector`, `port_allocator`; workflows `ticket_detector`, `workflow_detector`, `plan_index`; assist `assist_prompt_composer`, `assist_response_parser`; files `io_error_mapper` (→ `From` impls); reviews `review_composer`; language `json_rpc_framing`; architecture-guide naming rule.
  - Do: module-level free functions; the file keeps the concept's name; document the rule ("one main type per file, or the free functions of one stateless concept").
  - Done when: gate green.
  - Tests: tests.md T48. Depends on: T46. Parallel: wave B9 (no sessions/terminals/providers/agents/inbox files).

- [x] T49 Name the remaining cross-module rules — agent: rust-feature-builder · M · R1-19, R1-18, R3-15, R1-22, R1-29
  - Scope: providers contract (`ClaudeTool`), `sessions/.../provider_activity_mapper.rs`, `inbox/src/domain/types/request_kind.rs`, `inbox/.../pending_request.rs`, `inbox/src/application/services/pending_requests.rs`, `providers/.../{claude_tool_use,tool_call_paths}.rs`, `agents/.../tool_input_summary.rs`, `agents/.../on_session_stopped.rs`, sessions `SessionStatus` + events, `agents` `AgentStatusView`, `pulls/.../module_work_locations.rs`, `sessions/src/lib.rs` (`SessionCreated`).
  - Do: a `ClaudeTool` enum (`from_name`) in the providers contract replaces tool-name literals in four modules; `is_live()`/`is_running()` on `SessionStatus` (Session delegates) and `SessionStatusChanged::stopped_running()`; `AgentStatusView::is_live()` used by pulls, which logs the agents query error instead of `unwrap_or_default`; `SessionRequests` mutators return whether anything changed (clone only to publish); `SessionCreated` carries a snapshot/view, and `lib.rs` exports `SessionId`, not `Session`.
  - Done when: gate green.
  - Tests: tests.md T49. Depends on: T47. Parallel: wave B10 with T50–T52 (pulls: T49 edits `module_work_locations.rs`, T51 edits pulls `wiring.rs`/`lib.rs`).

- [x] T50 Unify wiring for runs, workflows and catalog — agent: rust-feature-builder · M · R2-12, R2-22, R3-13
  - Scope: `crates/{runs,workflows,catalog}/src/{wiring.rs,lib.rs}`, their `Cargo.toml`, their lines in `tauri/src/lib.rs`.
  - Do: the convention in feature.md "Wiring": one `<Module>Ports` + one `build(ports)`; production `new(..)` takes every required dependency (workflows no longer defaults to an in-memory repository until `storing_workflows_in`); delete `RunHandlers::persisted_with_ports`, `WorkflowHandlers::with_workflow_store`; test-only constructors and in-memory repos behind `#[cfg(any(test, feature = "test-support"))]`, enabled from `[dev-dependencies]`; remove `lib.rs` re-exports nobody uses (`RunStatus`, `RunOwner`, `RunId`, `PreviewUrl`, `RunCommandError`, `ProjectWorkflowRepository`, `WorkflowChoice`, `CatalogDocumentView`, …).
  - Done when: the release app build enables no `test-support` feature (`cargo tree -e features`); gate green.
  - Tests: tests.md T50–T54. Depends on: T44, T48. Parallel: wave B10 (each wiring task edits only its modules' lines in `tauri/src/lib.rs`; merge in order T50, T51, T52).

- [x] T51 Unify wiring for assist, resources, reviews and pulls — agent: rust-feature-builder · M · R2-12, R2-22, R3-13
  - Scope: as T50 for these crates (pulls' internal job commands re-exported only for tests go behind `test-support`; `ResourceUsage`, `UsageRow`, `AssistRequest`, `AssistRequestId` exports trimmed).
  - Do/Done when: as T50. Tests: tests.md T50–T54. Depends on: T48. Parallel: wave B10.

- [x] T52 Unify wiring for settings, changes, projects, files and language — agent: rust-feature-builder · M · R3-13, R3-22
  - Scope: as T50 for these crates.
  - Do: as T50; delete `LanguageHandlers::new`, `ProjectHandlers::with_inspector`; `LanguageHandlers::with_environment` / `StdioLanguageServerLauncher::with_base_env` / `ChangesHandlers::with_reader` private or behind `test-support`; `StopUnusedLanguageServersCommand` export behind `test-support`.
  - Done when: as T50. Tests: tests.md T50–T54. Depends on: T44, T48. Parallel: wave B10.

- [x] T53 Unify wiring for sessions and terminals — agent: rust-feature-builder · M · R1-07, R1-16, R3-13
  - Scope: `crates/{sessions,terminals}/src/{wiring.rs,lib.rs}`, their lines in `tauri/src/lib.rs`.
  - Do: `SessionPorts` builder (test defaults behind `test-support`) and a single `build(ports)` that never rebuilds; drop `with_project_worktrees`/`with_timings` rebuilds and the private rebuild fields; the in-memory path no longer hard-wires the real `git` CLI; terminals keeps one constructor taking `Arc<dyn ProcessEnvironment>` (delete `TerminalHandlers::new`, `with_base_env`); split `SessionHandlers::build` under 100 lines.
  - Done when: as T50. Tests: tests.md T50–T54. Depends on: T49. Parallel: wave B11 with T54.

- [x] T54 Unify wiring for providers, agents and inbox — agent: rust-feature-builder · M · R1-16, R3-13, R1-07 (inbox pattern)
  - Scope: as T53 for these crates; `shared/src/lib.rs` dead `command_name`/`failure_level`.
  - Do: as T50; providers takes only `Arc<dyn ProcessEnvironment>` (delete `ProviderHandlers::new`/`Default` that read the process env); remove the dead shared functions.
  - Done when: as T50. Tests: tests.md T50–T54. Depends on: T49. Parallel: wave B11.

- [x] T55 Give every module one lifecycle entry in the composition root — agent: rust-feature-builder · M · R3-06 (part 1)
  - Scope: `tauri/src/{lib.rs,shutdown.rs,webview_reload.rs,bindings.rs}`, each crate's `wiring.rs` (three methods).
  - Do: an `AppModule` trait in the composition root (`start(&self, app)`, `release_page(&self)`, `shutdown(&self)`) implemented per module; one ordered list drives start, page reload and shutdown (no per-module `try_state::<XHandlers>()` repetition); `collect_commands!` stays a single invocation, grouped by module.
  - Done when: adding a module = one list entry (+ its commands group); gate green.
  - Tests: tests.md T55. Depends on: T50–T54. Parallel: none — wave B12 alone (touches every wiring and the root).

- [x] T56 Let modules own their buses and split module construction — agent: rust-feature-builder · M · R3-06 (part 2), R3-24, R3-30, R3-23
  - Scope: `tauri/src/lib.rs`, crates' `wiring.rs` (bus accessors), `crates/language/src/wiring.rs`.
  - Do: each module owns its buses and exposes `subscribe` accessors; drop `Buses` and the loose `ProjectOpened` bus; `build_modules` split into per-module functions under 100 lines (remove its `too_many_lines` expect); `&tauri::App` instead of `&mut`; move the misplaced language-server comment; language's unused-server check starts from `start()` and returns a managed job handle stopped at shutdown (the constructor spawns nothing).
  - Done when: gate green; constructing handlers in tests starts no thread.
  - Tests: tests.md T56. Depends on: T55. Parallel: none — wave B13 alone.

- [x] T57 Link the desktop tests into one binary — agent: rust-feature-builder · M · R7-14
  - Scope: `tauri/tests/*.rs` → `tauri/tests/app/main.rs` + modules; keep separate binaries only for tests needing their own process (signals, instance lock, relaunch).
  - Done when: test build size/time before/after recorded in the task notes; gate green.
  - Tests: tests.md T57. Depends on: T56, T24. Parallel: wave B14 with T60 (T57 owns `tauri/tests/`).

- [x] T58 Enforce naming, tests location and ports in the Rust arch tests — agent: rust-feature-builder · M · R3-17, R3-18, R1-27 (allowance)
  - Scope: `crates/arch-tests/src/rules/` (+ fixtures); fixes for violations found.
  - Do: rules `tests-only-in-domain` (inline `#[cfg(test)]` only in domain; a sibling `tests.rs` declared `#[cfg(test)] mod tests;` allowed there), `repository-ports-in-domain`, `sublayer-naming` (`*_handler.rs` → `*Handler`; `*Command`/`*Query` in their sublayers; one main type or one concept's free functions per file; no I-prefixed traits), `application-uses-ports` (no `std::process`, `std::env`, `std::fs`, `std::net`, `std::os::unix::net`, `tokio::fs`, `tokio::net`, `notify`, `ignore`, `trash`, `nix`, `process`) and the same list added to `domain-is-pure`. One fixture per rule.
  - Done when: arch tests green with the new rules and no allowlist; gate green.
  - Tests: tests.md T58. Depends on: T57, T48. Parallel: wave B15 with T62 (T58 fixes `src`, T62 edits `tests`).

- [x] T59 Check cross-module adapters and the composition root, and harden the scan — agent: rust-feature-builder · M · R3-14 (rule), R3-19 (reduced scan), R3-33, R3-34
  - Scope: `crates/arch-tests/src/{tree_scan.rs,lib.rs,rules/cross_module_only_contract.rs,rules/*}`.
  - Do: rule: only `infrastructure/services/module_*.rs` (and `wiring.rs`) may use another module's `wiring`/handlers; scan `tauri/src` as class `CompositionRoot` with a reduced rule set (no handlers, no domain types, OS adapters only in listed adapter files); `read_dir` errors become violations; the contract rule reuses `PathRef::local_within` and an index of already-parsed files (no re-reading from disk).
  - Done when: fixtures per rule; gate green.
  - Tests: tests.md T59. Depends on: T58. Parallel: wave B16 with T61.

- [x] T60 Remove milestone markers and planning references from code — agent: rust-feature-builder · S · R3-26, R7-37, R2-33, R1-28
  - Scope: `tauri/src/{bindings.rs,shutdown.rs}`, root and `tauri` `Cargo.toml`, crate `lib.rs` docs (runs, assist, reviews, pulls, projects, terminals, providers, inbox), the ~40 Rust files citing `.CHANGELOG/`.
  - Do: drop `// --- mN-… ---` / `--- end ---` / `wNN:` / "Mxx" markers and group by module or purpose; replace `.CHANGELOG/…` citations with TECHNICAL.md section references (move any spike conclusion still needed into `docs/`); fix stale crate docs; add `# Errors` to contract-level public functions returning `Result`.
  - Done when: `git grep` finds no markers or `.CHANGELOG/` in `*.rs`/`Cargo.toml`; gate green.
  - Tests: tests.md T60. Depends on: T56. Parallel: wave B14.

- [x] T61 Move large inline domain tests to sibling files — agent: rust-feature-builder · S · R1-27
  - Scope: `sessions/.../session.rs`, `agents/.../{session_agents,agent_run}.rs`, `providers/.../{launch_plan,launch_options}.rs`, `inbox/.../pending_request.rs`.
  - Do: `#[cfg(test)] mod tests;` with a sibling `tests.rs` (allowed by T58), or split by concern.
  - Done when: production code reads without the test block; gate green.
  - Tests: tests.md T61. Depends on: T58. Parallel: wave B16.

- [x] T62 Replace fixed sleeps in Rust tests with deterministic waits — agent: rust-feature-builder · M · R1-10, R2-14, R3-36, R7-41, R3-35
  - Scope: `sessions/tests/{presentation/event_handlers.rs,infrastructure/activity_status.rs}`, `agents/tests/{infrastructure/transcript_watcher.rs,application/end_session_agents.rs,application/notify_silent_agent.rs}`, `workflows/tests/infrastructure/detection.rs`, `catalog/tests/infrastructure/watching.rs`, `runs/tests/application/runs.rs`, `assist/tests/application/cancel_assist.rs`, `pulls/tests/application/refresh_due_pull_requests.rs`, `terminals/tests/infrastructure/real_pty.rs`, `apps/aiside-hook` tests.
  - Do: negative assertions wait for a sentinel event published after the one under test; mtimes set explicitly with `File::set_modified`; fakes driven from the test thread (probe frees on its N-th call); the 4-in-flight cap asserted with a barrier; the env-var test sets its variable itself; a test asserts aiside-hook's wire constants equal the providers' (frame limit, version, default socket path).
  - Done when: no `sleep` used as a synchronization point in those tests; gate green.
  - Tests: tests.md T62. Depends on: T23, T24, T57. Parallel: wave B15.

- [x] T63 Sync TECHNICAL.md, the architecture guide and the plan states — agent: rust-feature-builder · M · R3-20, R7-21, R3-14 (doc), R7-15, R7-16, R7-18, R7-19, R7-20, R5-40, R7-24
  - Scope: `docs/TECHNICAL.md` (header, §2, §3.4, §3.6, §5 CPU paragraph, §6 sessions table, §8, §9), `.claude/skills/architecture-guide/SKILL.md`, `.CHANGELOG/*/PLAN.md` task/acceptance states.
  - Do: status header current; milestones M10–M17 and W-tracks listed (linking `.CHANGELOG/<slug>`); stack drift (no xterm `search`, git CLI only, no Handler trait); `sessions.launch_options` column; §8 becomes "Known limitations"; §5 CPU model = share of the machine, 25/50 % thresholds; §3.4/§3.6 list `process`, `test-support`, the new rules and crate classes; architecture-guide: all modules, full rules table, `Module*` adapters as entry points into another module, the free-function naming rule, lint policy; tick acceptance and task states in old plans (or drop that step from execute-plan — decided in T20).
  - Done when: docs match the code; gate green.
  - Tests: tests.md T63. Depends on: T59, T61. Parallel: wave B17 (docs only; the UI tree in §5 is T103's).

### Phase C — UI: R6 migration with the R4/R5 fixes folded in

- [x] T64 Add the UI architecture and duplicate tests in ratchet mode — agent: ui-feature-builder · M · R6 S0, R4-03 (measure)
  - Scope: new `ui/architecture.test.ts`, `ui/architecture.baseline.json`, `ui/duplicates.test.ts`, `ui/duplicates.baseline.json`.
  - Do: rules R1–R9 of feature.md "UI target architecture", parsing imports with the TypeScript compiler API (`isTypeOnly`, `vi.mock` and dynamic `import()` call sites); legacy paths mapped (`src/<x>/` = feature x; `api` = adapters; `store`/`components`/`i18n` = ui). Baseline entries are stable `rule | from → to` strings; a new violation fails; a fixed one still listed fails; `UPDATE_ARCH_BASELINE=1` regenerates. Duplicates: 8-line window over non-test `.ts/.tsx` (fakes, i18n, bindings, SVG icons excluded), baseline of today's pairs.
  - Done when: both tests run in `vitest`; baselines committed; gate green.
  - Tests: tests.md T64. Depends on: phase A merged. Parallel: wave C1 with T65, T66 (new files only).

- [x] T65 Stop whole-shell re-renders on session status ticks — agent: ui-feature-builder · S · R4-01, R4-19, R5-28
  - Scope: `ui/App.tsx`, `ui/sessions/store/activeContext.ts`, `ui/sessions/components/SessionPane.tsx`, `ui/runs/components/RunPane.tsx`, `ui/inbox/components/InboxDialog.tsx`.
  - Do: move the root lookup into a small `ActiveFileFinder` (or the finder dialog) and narrow `useActiveContext` selectors to primitives; panes select `s.activeId === id ? s.focusRequest : 0`; `InboxList` selects only shown names/providers (`useShallow`).
  - Done when: render-count tests show App and inactive panes do not re-render on a status tick or activation; gate green.
  - Tests: tests.md T65. Depends on: phase A. Parallel: wave C1 (T66 must not edit `App.tsx`).

- [x] T66 Use one backend-event convention — agent: ui-feature-builder · M · R5-01, R4-16
  - Scope: `ui/shared/hooks/useSubscription.ts` (+ ref-counted variant), `ui/workflows/components/useArtifactsWatch.ts`, `ui/reviews/components/useReviewEvents.ts`, `ui/assist/store/assistStore.ts` (listener only; keep T8's behaviour), `ui/projects/store/worktreesStore.ts`, `ui/updates/components/UpdateNotice.tsx`, `ui/sessions/components/useSessions.ts`, `ui/files/components/useFilesWatcher.ts`, `ui/changes/components/useChangesEvents.ts`.
  - Do: each feature exports a `use<Feature>Events()` root hook on `useSubscription` (ref-counted where several components share one listener); stores expose only `apply(change)`; the presentational `UpdateNotice` no longer subscribes; mount each new hook where the old one was mounted.
  - Done when: no hand-rolled `disposed`/unlisten code; gate green.
  - Tests: tests.md T66. Depends on: T8. Parallel: wave C1.

- [x] T67 Share UI test fakes, fixtures and the app harness — agent: ui-feature-builder · M · R4-34, R7-31, R5-35, R4-36, R5-36, R7-40
  - Scope: `ui/shared/testing/` (`renderApp`, `fakeEvent<T>()`, `resetStores()`), `ui/sessions/api/sessionsApi.fake.ts`, `ui/projects/api/projectsApi.fake.ts`, `ui/sessions/sessions.fixtures.ts`; the 7 test files that copy them (`sessions`, `sessionLaunch`, `workspace`, `sessionSets`, `runs`, `App`, `integration`); the 4 fakes with their own emitter; the 37 microtask-loop sites; `languageConnections.test.ts`; `setup.ts` canvas stub.
  - Do: one harness with overridable fakes; await promises or use `findBy*`/`waitFor`/fake timers instead of `for (i<10) await Promise.resolve()` and real 20 ms timeouts; stub `HTMLCanvasElement.prototype.getContext` in setup.
  - Done when: duplicate test clusters gone (jscpd one-off); no jsdom canvas warnings; gate green.
  - Tests: tests.md T67. Depends on: T66. Parallel: wave C2 with T68 (T68 leaves shims, so imports in tests still resolve).

- [x] T68 Move platform adapters to shared/adapters with one command-error guard — agent: ui-feature-builder · M · R6 S1 (part 1), R4-06, R5-05, R5-26
  - Scope: `ui/shared/api/` → `ui/shared/adapters/` (one-line re-export shims left at the old paths, removed in T103); the 14 + 11 `is<X>CommandError` guards and `toError`/`"unexpected"` mappers in every `*/api/*Api.ts`; `ui/catalog/store/catalogStore.ts`, `ui/workflows/store/plansIndexStore.ts`, `ui/pulls/store/pullsStore.ts`, `ui/pulls/components/PullRequestSection.tsx`.
  - Do: `isCommandError(kinds)` factory and `toUiError(guard, error, what)` in `shared/adapters/commandError.ts`; every feature uses them; `PullLookup.error` typed as the kind union and translated directly.
  - Done when: one guard implementation; the api-pair duplicates leave the duplicates baseline; gate green.
  - Tests: tests.md T68. Depends on: T64. Parallel: wave C2.

- [x] T69 Share paths, formatters and small typing helpers — agent: ui-feature-builder · M · R6 S1 (part 2), R4-07, R4-08, R4-09, R5-24, R7-30, R5-25, R5-33, R5-37, R4-29
  - Scope: `ui/shared/lib/{paths,format,list}.ts`; basename/isInside copies (`CommandPalette.tsx`, `WorkContextSelector.tsx`, `runText.ts`, `locationOrigin.ts`, `PaneHeader.tsx`, `paneGrid.ts`, `changesStore.ts`, `fileStatusStore.ts`, `runsStore.ts`, `files/store/paths.ts`); byte/duration formatters (`formatBytes.ts`, `formatSize.ts`, `usageFormat.ts`, `UpdateNotice.tsx`, `describeAgentRun.ts`, `describePullRequest.ts`); `layoutStorage.ts`, `panelLayoutStorage.ts`, `visibilityStorage.ts`, `cliNoticeStorage.ts`; `toasts`/`overlays` → `ui/shared/state/`; the 4 + 3 unchecked casts; the `", "` joins; `eslint.config.js`.
  - Do: `baseName`, `isInside`, `relativeTo`; one byte formatter (Intl units) and one duration formatter; all four storages on `localPreferences`; `pickOption(options, value)` guard, `sessionSlotShortcut(index)`; `formatList` on `Intl.ListFormat`; ESLint `@typescript-eslint/no-restricted-imports` with `allowTypeImports` for `@/bindings` and `@tauri-apps/*` outside adapters.
  - Done when: copies deleted; gate green.
  - Tests: tests.md T69. Depends on: T68. Parallel: wave C3 with T70.

- [x] T70 Build the keyed-resource helper and move the first stores onto it — agent: ui-feature-builder · M · R5-02, R5-06, R5-23, R5-34
  - Scope: new `ui/shared/lib/{resource,records}.ts`; `ui/agents/store/agentsStore.ts`, `ui/reviews/store/reviewsStore.ts`, `ui/catalog/store/catalogStore.ts`, `ui/workflows/store/{sessionProgressStore,artifactsStore}.ts`.
  - Do: `createKeyedLoader` (load states, latest-answer-only tickets, in-flight dedupe) and record helpers (`omitKey`, `upsertById`, `filterRecord`); these stores use them, add `forget(sessionId/location)` run from one shared session-closed hook, keep module-level state inside the store and reset with `getInitialState()`; `sessionProgressStore` stops re-fetching every location ever seen.
  - Done when: closed sessions leave no entries; gate green.
  - Tests: tests.md T70. Depends on: T66, T68. Parallel: wave C3.

- [x] T71 Move the remaining stores onto the keyed-resource helper — agent: ui-feature-builder · M · R5-02, R5-06, R5-23, R5-34
  - Scope: `ui/pulls/store/pullsStore.ts`, `ui/settings/store/appSettingsStore.ts`, `ui/storage/store/storageStore.ts`, record-helper copies in `inboxStore`, `resourcesStore`, `assistStore`, `languageNoticeStore`; the ~20 `reset*Store` test exports.
  - Do: as T70; one `resetStores()` test helper replaces the per-store resets.
  - Done when: no record-helper copies; gate green.
  - Tests: tests.md T71. Depends on: T70. Parallel: wave C4 with T72.

- [x] T72 Create the design-system level folders — agent: ui-feature-builder · S · R6 S2
  - Scope: `ui/shared/ui/{atoms,molecules,organisms,templates}/`, `components.json`, ESLint globs.
  - Do: `git mv` the 13 shadcn primitives, PathText and SectionHeading to `atoms/` (pure-move commit first), re-export shims at the old paths; `components.json` `ui` alias → atoms; ship the codemod and path map under `apps/desktop/ui/scripts/migrate/`.
  - Done when: architecture test DS rules pass for moved files; gate green.
  - Tests: tests.md T72. Depends on: T69. Parallel: wave C4.

- [x] T73 Add the display atoms and adopt them — agent: ui-feature-builder · M · R6 S3 (part 1)
  - Scope: new atoms `kbd`, `status-dot`, `badge`, `labeled-icon`, `progress-bar`, `sparkline`; `shared/shortcuts/KeyHint.tsx`; the inline copies listed in feature.md "Design-system inventory" except `ui/runs/components/PreviewPane.tsx` (T74's).
  - Do: build each atom (props only, no i18n); replace the copies; features keep their tone → label mappings.
  - Done when: copies gone; gate green.
  - Tests: tests.md T73. Depends on: T72. Parallel: wave C5 with T74.

- [x] T74 Add the interaction atoms and one accessible splitter — agent: ui-feature-builder · M · R6 S3 (part 2), R4-14, R4-15
  - Scope: new atoms `resize-handle` (orientation, value/min/max, keys, double-click reset, pointer capture with cancel), `inline-edit-input`, `command-item`; `shared/hooks/usePointerDrag`; `PanelResizeHandle.tsx`, `ResizableSplit.tsx`, `RightPanel.tsx` splitter, `ui/runs/components/PreviewPane.tsx`, `useSessionDrag.ts`, `useDockDrag.ts`, `files/components/NameInput.tsx`, `SessionRenameInput.tsx`, `PaletteItem.tsx`.
  - Do: the four splitters use one handle (`aria-valuemax` present, `pointercancel` ends the drag); both threshold drags on `usePointerDrag`.
  - Done when: a cancelled drag never leaves `dragging` true; gate green.
  - Tests: tests.md T74. Depends on: T72. Parallel: wave C5.

- [x] T75 Add warning and success theme tokens — agent: ui-feature-builder · S · R5-14
  - Scope: `ui/index.css` (tokens, AA in light and dark), the 36 raw `text-amber-*`/`emerald-*`/`red-*` sites except the diff renderers (T76's).
  - Do: `--warning`/`--success` tokens like `--usage-*`; replace the raw classes.
  - Done when: no raw palette classes for status colours; gate green.
  - Tests: tests.md T75. Depends on: T73. Parallel: wave C6 with T76, T77.

- [x] T76 Add the feedback molecules — agent: ui-feature-builder · M · R6 S4 (part 1), R5-11, R5-13
  - Scope: molecules `alert`, `notice`, `panel-status` (+ `WatchOffNote`), `confirm-dialog`, `inline-diff`; the 4 error alerts and inline copies, the 4 notices, `ArtifactsPanel.tsx`, `SkillsPanel.tsx`, `DocumentList.tsx`, `LanguageServersPage.tsx`, `ConfirmDeleteDialog.tsx`, `DiscardChangesDialog.tsx`, `inbox/components/{RequestDetail.tsx,lineDiff.ts}`, `agents/components/{SubagentTimeline.tsx,transcriptTimeline.ts}`; `common.retry` key.
  - Do: one `PanelStatus` (loading/empty/error + retry) and "live updates off" note; "Try again" from `common.retry` only; one `InlineDiff` with theme tokens and sr-only "added"/"removed" labels.
  - Done when: duplicates removed from the baseline; gate green.
  - Tests: tests.md T76. Depends on: T73. Parallel: wave C6 (T77 owns `PlansIndexDialog.tsx` and `InboxDialog.tsx`).

- [x] T77 Add the dialog molecules — agent: ui-feature-builder · M · R6 S4 (part 2), R5-12, R4-12, R4-13, R5-19
  - Scope: `shared/ui` dialog (position variants `bottom-right`, `top`; `DialogHeader` with close), `DialogForm`/`submitOnEnter`, `useAsyncSubmit`, `NameField`, `ErrorLine`, `useReturnFocus`; `InboxDialog.tsx`, `PlansIndexDialog.tsx`, `SessionSetDialogs.tsx`, `NewSessionDialog.tsx`, `RestoreSessionsDialog.tsx`, `SessionRenameInput.tsx`, `inbox/store/inboxStore.ts` (no DOM node in the store).
  - Done when: both raw-Radix dialogs use the DS dialog; the SessionSetDialogs internal clones are gone; gate green.
  - Tests: tests.md T77. Depends on: T74. Parallel: wave C6.

- [x] T78 Add the form and utility molecules — agent: ui-feature-builder · M · R6 S4 (part 3), R5-20, R5-21, R5-22, R5-27, R5-39
  - Scope: molecules `form-field`, `labeled-select`, `resizable-split`, `external-link`; hooks `useFieldErrors`, `useCopyToClipboard`, `useDebouncedRequest`; settings pages, `FeaturePicker.tsx`, `TicketPicker.tsx`, `PullRequestSection.tsx`, `TicketHeader.tsx`, `RequestDetail.tsx` (link only), `KeybindingsTransfer.tsx`, `MissingLanguageServerNotice.tsx`, `useProfilePreview.ts`, `SendReviewDialog.tsx`, `AssistPrompt.tsx`.
  - Do: replace the copies; clipboard only through `shared/adapters/clipboard`; one `PREVIEW_DELAY_MS`; the profile preview keeps args in a ref instead of a JSON round-trip.
  - Done when: duplicate pairs FeaturePicker/TicketPicker gone; gate green.
  - Tests: tests.md T78. Depends on: T76, T77. Parallel: wave C7 with T79, T80.

- [x] T79 Make the code and markdown views design-system organisms — agent: ui-feature-builder · M · R6 S5 (part 1)
  - Scope: `files/components/editor/{CodeMirrorView.tsx,codeMirrorSetup.ts}` → `shared/ui/organisms/code-view.tsx` + `shared/lib/codemirror/`; `HighlightedCode`, `MarkdownContent` (+ css), `InlineMarkdown` (+ `inlineText.ts`); the files index re-exports them.
  - Do: link handling through props (`onOpenLink`/`resolveLink`) instead of importing the opener and `files/store/paths`.
  - Done when: updates → files and two assist → files edges leave the baseline; gate green.
  - Tests: tests.md T79. Depends on: T76. Parallel: wave C7.

- [x] T80 Build one command dialog for the palette and the file finder — agent: ui-feature-builder · M · R6 S5 (part 2), R4-27
  - Scope: `shared/ui/organisms/command-dialog.tsx`; `sessions/components/CommandPalette.tsx` (shell only), `files/components/FileFinderDialog.tsx`.
  - Do: cmdk + DS dialog + input + command item; the finder stops hand-rolling a combobox.
  - Done when: the FileFinder/CommandPalette duplicate pair is gone; gate green.
  - Tests: tests.md T80. Depends on: T74. Parallel: wave C7.

- [x] T81 Create the layout feature — agent: ui-feature-builder · M · R6 S6a
  - Scope: `shared/layout/{panelLayoutStore,panelLayout,appearanceStore,paneMaximize,rightDock,panelToggle}.ts`, `PanelRail.tsx`, `PanelToggleButton.tsx` → `ui/layout/` (legacy-mapped until T100).
  - Done when: `shared/layout` holds no stores; gate green.
  - Tests: tests.md T81. Depends on: T78, T79, T80. Parallel: wave C8 with T85.

- [x] T82 Make the shell pieces prop-driven design-system components — agent: ui-feature-builder · M · R6 S6b, R4-30 (dock tabs)
  - Scope: `AppShell` → template; `RightPanel` + `useDockDrag` → organism `dock-panel`; `StatusBar` and `Toaster` → organisms; `App.tsx` gets the tab catalogue and `pingBackend` for now.
  - Do: dock tabs are registered by the composition (no hard-coded `changes/subagents/artifacts/skills` in shared); the shortcut action catalogue stays central (feature.md decision).
  - Done when: `shared/` has no feature knowledge except i18n; gate green.
  - Tests: tests.md T82. Depends on: T81. Parallel: wave C9 alone.

- [x] T83 Create the app composition root folder — agent: ui-feature-builder · S · R6 S7 (part 1)
  - Scope: `main.tsx`, `App.tsx`, root tests (`App`, `integration`, `worktrees`, `rightPanelDock`, `errorKinds`) → `ui/app/`; `shared/testing/quietBackend.ts` and the T67 harness → `ui/app/testing/`; `index.html`, vitest `setupFiles`.
  - Done when: nothing imports `app/`; `shared/testing` holds only setup and jsdom shims; gate green.
  - Tests: tests.md T83. Depends on: T82. Parallel: wave C10 alone.

- [x] T84 Give each feature its own translation catalog — agent: ui-feature-builder · M · R6 S7 (part 2), R4-05, R5-16, R5-17, R4-40
  - Scope: `ui/shared/i18n/`, every feature's catalogs, new `ui/app/i18n/{resources.ts,i18next.d.ts}`, `features`' `i18n.ts` public entries (legacy paths until T92).
  - Do: `shared/i18n` keeps the engine and `common.*`; the inline `layout`/`panes`/`projects`/`sessions`/`shortcuts` sections move to their features; one `<feature>/i18n/{en,es}.ts` convention mounted under the feature's name (projects' three namespaces merged); provider names once under `providers.names.*`, owned by providers; `TranslationKey` derived from the augmented types.
  - Done when: the 6 madge i18n cycles and every shared → feature edge are gone; Spanish still complete (i18n test); gate green.
  - Tests: tests.md T84. Depends on: T83. Parallel: wave C11 with T86 (T86 owns `app/App.tsx`).

- [x] T85 Split the sessions store — agent: ui-feature-builder · M · R4-17, R4-20, R4-21
  - Scope: `ui/sessions/store/sessionsStore.ts` → sessions domain store, sessions-UI store (dialog, rename, focus), `ui/providers/store/` (detection); `ProjectSessionList.tsx`; `workContextActions.ts`.
  - Do: `sidebarOrder` takes the project order (or `useSidebarOrder()` subscribes to both stores); `activate` is a setter and the cross-store orchestration moves into `showSession`.
  - Done when: no store reads another store's `getState()` inside a selector; gate green.
  - Tests: tests.md T85. Depends on: T71. Parallel: wave C8.

- [x] T86 Move session use cases out of components and the root — agent: ui-feature-builder · M · R4-23, R4-38, R4-18, R4-24
  - Scope: `CommandPalette.tsx`, `workContextActions.ts`, `paneGrid.ts` (first-session lookup only), `sessionSetActions.ts`, `app/App.tsx`, `sessionActions.ts`, `shared/state/overlays.ts`.
  - Do: one `firstSessionOf(projectId)` selector and one `showProject` use case; `onSessionsRestored` and `openFileForLanguage` become sessions/files use cases wired by App; one dialog/overlay registry that `focusAfterMenu` checks (palette, finder, settings included); `sessionSetActions` uses `sessionErrorText`.
  - Done when: gate green.
  - Tests: tests.md T86. Depends on: T85, T83. Parallel: wave C11.

- [x] T87 Create the workbench feature with the pane grid — agent: ui-feature-builder · M · R6 S8a (part 1), R4-03
  - Scope: `paneGrid.ts`, `ProjectPaneGrid.tsx`, `SessionWorkspace.tsx`, `DocumentPanes.tsx`, `PaneHeader.tsx`, `usePaneShortcuts.ts`, `useSessionDrag.ts` → `ui/workbench/`; a pane-kind registry; an `openPane(id)` port in `layout` implemented by workbench and used by `RunPane.tsx`, `PreviewPane.tsx`, `runActions.ts`.
  - Do: pure `git mv` commit, then imports (codemod in `scripts/migrate/`); files/changes/runs register their pane kind, params and release handlers.
  - Done when: sessions → runs and sessions → changes edges leave the baseline; gate green.
  - Tests: tests.md T87. Depends on: T84, T86. Parallel: wave C12 alone.

- [x] T88 Split the pane grid into a layout model and a dockview adapter — agent: ui-feature-builder · M · R4-02, R4-25, R4-33
  - Scope: `ui/workbench/paneGrid.ts` (951 lines) → pure layout model (tested without React/dockview) + dockview adapter; pane focus/measure handles via the registry; `PreviewSlot.tsx`, `PreviewPane.tsx` measuring.
  - Do: no `querySelector` into other features' DOM (`.cm-content`, `[data-preview-pane] input`, `[data-project-grid]`); grid size comes from the workbench; drop `isEmptyPaneId` and the second `findSession`.
  - Done when: gate green.
  - Tests: tests.md T88. Depends on: T87. Parallel: wave C13 alone.

- [x] T89 Move the sidebar, palette and shortcut sheet to the workbench — agent: ui-feature-builder · M · R6 S8b (part 1), R4-26 (palette)
  - Scope: `SessionSidebar.tsx`, `ProjectSessionList.tsx`, `SessionSubagentList.tsx`, `ActiveSessionStatus.tsx`, `CommandPalette.tsx`, `shared/shortcuts/ShortcutSheet` → workbench; shared "group by scope" helper with Settings → Keyboard.
  - Do: `PaletteItems` split into section components + `usePaletteSections`.
  - Done when: agents ↔ sessions, catalog ↔ sessions, inbox ↔ sessions, resources ↔ sessions, sessions ↔ workflows cycles leave the baseline; KeyboardSettingsPage/ShortcutSheet duplicate gone; gate green.
  - Tests: tests.md T89. Depends on: T88. Parallel: wave C14 alone.

- [x] T90 Compute the work context in the workbench and pass it down — agent: ui-feature-builder · M · R6 S8b (part 2)
  - Scope: `sessions/store/activeContext.ts` → workbench; `WorkContext` type → projects domain; Changes, Subagents, Artifacts, Skills panels and the file tree take it as a prop; `ProjectSettingsDialog` → workbench with Run and Artifacts pages as slots; `WorktreeLabel` → projects; `ProviderIcon` → providers.
  - Done when: projects ↔ runs, projects ↔ workflows, changes ↔ sessions cycles leave the baseline; gate green.
  - Tests: tests.md T90. Depends on: T89. Parallel: wave C15 alone.

- [x] T91 Break the last feature cycles with slots — agent: ui-feature-builder · M · R6 S8c, R5-29, R5-30
  - Scope: diff pane review slots (reviews → changes only); file tree decorations and editor gutter + assist extension injected by workbench (`CodeEditor.extraExtensions`); `sessions` `sendToSession` action (input blocker, `typeIntoSession`, refusal toast, terminal focus) adopted by catalog `useInSession`, runs `sendRunOutput`, reviews, inbox; session-status types moved down; `ReviewedDiff.tsx` switches to split mode inside `requestJump`; `InboxDialog.tsx` asks `PlanReview` to focus its feedback (no global `querySelector`).
  - Done when: the feature graph has no cycle (R7 leaves the baseline); gate green.
  - Tests: tests.md T91. Depends on: T90. Parallel: wave C16 alone.

- [x] T92 Add public feature entries and the boundary rule for production code — agent: ui-feature-builder · M · R6 S9 (part 1), R4-37, R5-09
  - Scope: `ui/features/<x>/index.ts` at the final path, re-exporting from legacy folders, in DAG order (leaves first); codemod of every production deep cross-feature import (incl. `app/`); `files/index.ts` stops exporting the raw `useEditorStore` (selectors/use cases instead).
  - Done when: rule R6 has no production entries in the baseline; gate green.
  - Tests: tests.md T92. Depends on: T91. Parallel: wave C17 alone.

- [x] T93 Add public test entries and move test imports onto them — agent: ui-feature-builder · M · R6 S9 (part 2)
  - Scope: `ui/features/<x>/testing.ts` (fakes + fixtures); codemod of test deep imports to `@/features/<x>` / `@/features/<x>/testing` (`vi.mock` of adapters allowed).
  - Done when: rules R6 and R9 have empty baselines; gate green.
  - Tests: tests.md T93. Depends on: T92. Parallel: wave C18 alone.

- [x] T94 Split settings, language, providers, storage and updates into domain/adapters/ui — agent: ui-feature-builder · M · R6 S10a, R5-08, R5-18
  - Scope: `ui/{settings,language,providers,storage,updates}/` → `ui/features/<x>/{domain,adapters,ui}`.
  - Do: the R6 S10 recipe (feature.md); UI language saved through `appSettingsStore.update({ general: { uiLanguage } })`, `settingsStore` and the legacy commands' callers deleted, one `LanguageSelect`; LSP client classes and the backend fake → `language/adapters/lsp/` with a notices port passed in.
  - Done when: these features have no legacy folder; gate green.
  - Tests: tests.md T94–T100. Depends on: T93. Parallel: wave C19 with T95–T100 (disjoint features; each edits only its own index and `features/<x>/i18n.ts`).

- [x] T95 Split terminals and files — agent: ui-feature-builder · M · R6 S10b, R4-26 (FileTree), R4-39 (files)
  - Do: recipe; `FileTree` split with `useTreeMenu`; `FileFinderDialog` calls a files use case, not the api. Tests: tests.md T94–T100. Depends on: T93. Parallel: wave C19.

- [x] T96 Split projects, session-status and session-sets — agent: ui-feature-builder · M · R6 S10c
  - Do: recipe; `sessions/sets` → `session-sets`, `sessions/status` → `session-status`. Tests: tests.md T94–T100. Depends on: T93. Parallel: wave C19.

- [x] T97 Split sessions — agent: ui-feature-builder · M · R6 S10d, R4-26 (NewSessionForm), R4-32
  - Do: recipe; `NewSessionForm` split with `useNewSessionForm`; delete `renameActiveSession`; un-export file-internal helpers. Tests: tests.md T94–T100. Depends on: T93. Parallel: wave C19.

- [x] T98 Split agents, inbox, pulls and resources — agent: ui-feature-builder · M · R6 S10e, R5-15
  - Do: recipe; the subagent timeline appends incrementally, `TimelineEntry` memoized on its item, virtualized past a threshold. Tests: tests.md T94–T100. Depends on: T93. Parallel: wave C19.

- [x] T99 Split changes, reviews, catalog and assist — agent: ui-feature-builder · M · R6 S10f, R4-22, R4-28, R4-39 (changes), R5-38 (catalog)
  - Do: recipe; pop-out leaves `diffWindowStore` (the store records an error kind, the UI translates and toasts); `DiffView` `pickable` memoized at the caller with a type guard (no comma string + cast); `DiffWindow` calls a use case; `useInSession.ts` → `inSession.ts`. Tests: tests.md T94–T100. Depends on: T93. Parallel: wave C19.

- [x] T100 Split runs, workflows, layout and workbench — agent: ui-feature-builder · M · R6 S10g, R4-26 (ContextPreview), R4-39 (runs)
  - Do: recipe; `ContextPreview` split; `RunSettingsPage` calls runs use cases. Tests: tests.md T94–T100. Depends on: T93. Parallel: wave C19.

- [x] T101 Test sessions features at their own boundary — agent: ui-feature-builder · M · R4-35 (part 1)
  - Scope: `sessions`, `sessionLaunch`, `workspace`, `sessionSets` test files.
  - Do: test at component/use-case boundary with feature fakes; full-App rendering stays in `app/integration.test.tsx`.
  - Done when: those files no longer `render(<App />)`; their run time roughly halves (record before/after); gate green.
  - Tests: tests.md T101. Depends on: T94–T100. Parallel: wave C20 with T102.

- [x] T102 Test runs and worktrees at their own boundary — agent: ui-feature-builder · M · R4-35 (part 2)
  - Scope: `runs`, `worktrees`, `App` test files. Do/Done when: as T101. Tests: tests.md T102. Depends on: T94–T100. Parallel: wave C20.

- [x] T103 Make the UI architecture strict and update the frontend docs — agent: ui-feature-builder · M · R6 S11, R7-45, R7-17, R4-32, R5-38
  - Scope: DS and `shared/api` shims deleted (codemod to final paths); `architecture.baseline.json` deleted (strict) + rule R10; duplicates baseline empty; ESLint globs `src/features/*/adapters/**`; `tsconfig.app.json` (vite/client) / `tsconfig.node.json` (vite config, tests); TECHNICAL §5 tree and rules, `architecture-guide` and `module-guide` frontend sections; one-off `pnpm dlx knip` audit and deletion of the dead exports it finds.
  - Done when: architecture and duplicate tests strict and green; docs match; gate green.
  - Tests: tests.md T103. Depends on: T101, T102, T63. Parallel: wave C21 alone.

## Follow-ups found during phase A
- Timing-sensitive tests under load: `assist` `claude_headless::past_its_timeout_it_is_killed_and_ends_timed_out` (600 ms timeout) and `workflows` `large_changelog` speed budget — fold into the test-helpers task (`eventually`, no fixed budgets on a loaded machine).
- Artifacts: when the panel loaded but the watch failed, the "live updates off" note has no Try again button (`ArtifactsPanel.tsx`).
- Plans index: links inside a row's current-task label are covered by the row's click area.
- `FollowChangesHandler` still calls `watcher.watch` under the `followed` lock; `portable_pty_host.rs` waiter (~line 207) drops the removed entry under the map lock.
- `language`: `abort_started` path has no test (only reachable when a thread fails to spawn).
- TECHNICAL.md run statuses lack `restarting`; `FileSystem` port doc should promise atomic saves; `AssistantSettingsPage` description uses a frozen `formatShortcut`.
- Shared `CARGO_TARGET_DIR` across parallel worktrees makes the bindings test flip between branches: give each builder its own target dir or rebuild before the bindings check.

### Follow-ups found during phases B and C

- Done: the slow UI tests (`ArtifactsSettingsPage`, `sessionLaunch` and four others) paste long input instead of typing it, the custom-profile scenario is split in four, and a hidden 1 s wait is gone; 10/10 under full load. Shared `paste()` helper in `shared/testing/paste.ts`.
- Unwatching a projects worktree now waits for a report in flight (`git worktree list`, up to 5 s), so quitting can wait that long (T36). Revisit in the performance step.
- The pulls polling job is left detached on purpose so a slow `gh` never delays quitting (T29).
- An `agents-changed` event arriving after its session closed re-creates a small runs entry; fixing it needs a closed-sessions record or readers that load first (T70/T71).
- The terminals UI has no error-kind list or error strings, so `TerminalErrorKind::Internal` has no UI text.
- Three capped reads still check the size and then read (TOCTOU) instead of using T40's `read_text_capped`: `settings/.../fs_ghostty_config_files.rs`, `changes/.../working_tree_files.rs` and the files module's own `ReadFileHandler`. `FilesError::Io` still keeps its cause as a string, so catalog I/O errors name the path twice. Pick these up with T48 or in the security review.
- `visible_entries` (T40) lists FIFOs and sockets as files; runs and catalog used to skip them.
- T43: each workflows setup handler builds its own `WorkflowSetupWriter`; build it once in `wiring.rs` now that T40 is merged. The UI still types the setup's profile as `WorkflowProfileDraft_Serialize` (same shape as `WorkflowProfileFormView`).
- T85 keeps `focusRequest` in the sessions store (it changes with `activeId`); `sessions/`, `providers/` and `projects/` got `index.ts` public entries ahead of T92.
- The shared UI Rust target goes stale across worktrees: touch `crates/*/tests/*.rs` and `apps/*/tests/*.rs` before the gate.
- T46 left two path types outside the shared rule: pulls `known_folder.rs` (`PathBuf::from` + absolute check only) should use `AbsolutePath`; changes `RepoPath` keeps its own stricter rule. Reviews still says "must not contain `.` or `..`" though `.` is now normalized away.
- T45: when the output poll's write fails, the status change stays in memory (event published, session marked unsaved, written on its next save/update) instead of rolling back. S45.2 "writes nothing" is measured in the infrastructure tests only; T53's `SessionPorts` could add an application-level fake. Settings' remembered launch options still store the providers UI type. T63 could document the stored session formats in TECHNICAL.md §6.
- T48 converted only its listed files. Unit-struct namespaces remain in other domain services (runs `annotation_composer`, files `fuzzy_file_matcher`, settings `ghostty_importer`, projects `worktree_attribution`, language `lsp_lifecycle`), in providers/agents/sessions helpers, and in every presentation gateway and event handler (`OnX`, `XGateway`). T58's `sublayer-naming` rule must either convert them or allow gateways and event handlers explicitly; narrow S48.1 accordingly.
- T83: `quietBackend.ts` and the generic test helpers (`renderApp`, `settle`, `mockApi`, `fakeEvent`, `paste`, `resetStores`) stay in `shared/testing` (feature and design-system tests use them; moving them into `app/` would add R8 entries); `shared/testing` imports no feature or app. T103 places them and the root test files (`architecture.test.ts`, `duplicates.test.ts`, `platformImports.lint.test.ts`, baselines). Five feature tests still render `App` until T101/T102.
- T47: `TerminalProcessView`, `SessionProcessView` and the resources domain still carry the session id as `String`; pulls `module_work_locations` still parses `SessionView.id` (T49's snapshot could type it). `ListSessionAgents` can no longer fail for other modules, so T49's "pulls logs the agents query error" no longer applies to that call. The UI's `SpawnTerminalCommand` doc still mentions `launch` (kept so bindings stay identical).
- T52: `SettingsHandlers::in_memory()` and the in-memory settings repository can't be gated yet (sessions' production `build` calls them; other crates' tests use them) — gate after T53 with feature flags in those crates' dev-dependencies. Projects' `reading_defaults_from` and language's `reading_settings_from` still apply settings after construction. `restrict_roots_to` stays post-construction (Appendix 1).
- T49: pulls still parses `SessionView.id` (needs a typed open-sessions query with each session's active worktree; now logs a malformed id). `ToolCallPaths` and `ToolInputSummary` are still unit-struct namespaces (see the T48 note). S49.2 lives in agents' tests (the query can no longer fail).
- T53: sessions' `build` is exactly at the 100-line limit (no destructuring); `notify_session_attention` is still created when notifications start (needs the `AppHandle`); `start_event_handlers`/`start_attention_notifications` still take buses from outside (T55/T56). Tests outside sessions/terminals use the production `TerminalHandlers::new` with in-memory settings; app tests that spawn a default shell pick `/bin/sh` through Settings.
- T50: runs `presentation/commands/pick.rs` imports `crate::wiring` (presentation → wiring). The `aiside-hook` test `an_oversized_payload_loses_the_tool_output_but_still_arrives` stalled >20 min once under load (T62 should look at it). Catalog `new` takes `CatalogHomes` (with `from_env()`), workflows `new` requires the pool and projects.
- T54: `SettingsHandlers::in_memory()` is now also used by app tests for stall thresholds; `command_name`/`failure_level` are private in `command_failure.rs`, not deleted (still used there).
- T87: `useSessionDrag` stays in sessions until T89 moves the sidebar; the sidebar gets the running section and row indicator through slot props from `App`; new public entries `changes`, `runs`, `workbench` (+`testing`), `layout/testing`, `sessions/status`, and the sessions/projects entries expose some raw stores (T92 should tighten). The diff and preview kinds still focus by querying their own DOM, and preview sets its minimum size on dockview directly (T88).
- T55: start/shutdown order shifted (notification plugin before projects; hook listener now stops after all modules; projects stop watching first). Quit time not timed against the old commit — check in the performance step. `wiring.rs` is now each module's lifecycle entry (T63 docs). The final "exiting" log no longer carries the killed-terminals count.
- T89: `R7 | sessions → agents` stays (from `activeContext.ts`, `WorkContextSelector.tsx`, `workContextActions.ts` — T90 scope); `agents → sessions` and `workflows → sessions` stay in the same SCC until T90/T91. The duplicates baseline is gone (test is strict). The sidebar could import runs' slot from `@/runs` instead of `App` slot props.
- T56: bus accessors return `&dyn EventBus<E>`, so a borrowing module could still publish; a subscribe-only `EventSource<E>` supertrait in shared would close that. T63 docs: each module owns its buses.
- T60: `.CHANGELOG/` stays in workflows and its test data on purpose (the bundled SDD preset reads `.CHANGELOG/<ticket>/PLAN.md` in users' repos), so S60.1's literal grep can't pass; the guard `arch-tests/tests/no_planning_references.rs` checks plan references instead. 118 Tauri command functions and 14 composition-root functions have no `# Errors` section.
- T57 numbers: desktop test binaries 28 → 5 (shared `tests/app/` + `signals`, `logging`, `watchers_shutdown`, `instance_lock`); 137 tests before and after; test-only rebuild 2.9 s/44 s CPU → 2.1 s/6.2 s; after touching `src/lib.rs` 8.2 s/60 s → 6.2 s/16 s; test executables 1.17 GB → 0.31 GB; crate test run ~9.5 s → ~2.5 s. Two shared-binary flakes fixed (relaunch `ETXTBSY` via a fixture symlink; `command_failure_logs` tracing interest cache via a second subscriber).
- T58: gateways and event handlers converted to module functions (`on_x::start`, `x_gateway::start`), no allowlist; runs preview label moved to `domain/services/preview_webview_label.rs`. T63: list the new arch rules in TECHNICAL.md §3.6; narrow S48.1 in tests.md.
- T91: R7 is 0 (no feature cycles). A jump to an old-side comment while the diff is popped out also sets the main window's saved layout to side by side. `CodeEditor.test`/`FileTreePanel.test` keep deep imports into changes (T93).
- T61: `workflows/src/domain/model/workflow_profile.rs` has a ~420-line inline test module too (outside T61's scope).
- T59: the composition root's allowed OS adapter files are a hard-coded list in `composition_root_only_wires.rs`; webview crates (webkit2gtk, gtk, gdk, cairo) aren't in its OS list; `AppLifecycleEvent` stays in the root. T63: TECHNICAL.md §3.6 must say the root is scanned and list both new rules.
- T92: new entries re-export via relative paths (`../../<x>/...`); T94–T100 turn them into `./ui/...`. Baseline left: 178 R6 test entries (T93) + 4 R8.
- T62: sleeps remain in ~20 test files outside scope (pulls `pull_request_for.rs:213`, agents/inbox/projects/reviews/pulls `event_handlers`, providers `hook_listener`/`hook_support`, language, desktop `tests/app`). New seam `AISIDE_HOOK_BUDGET_MS`; hook constants test lives in `aiside-hook/src/main.rs`. Some cases can pass vacuously (late-folder transcript, slow 5th pulls worker).
- T93: R6 rule widened — inside `vi.mock("<adapter>", factory)`, `import("<adapter>.fake")` counts as part of the mock (T103: put this wording in feature.md and TECHNICAL §5). Test entries now include stores/hooks/components; `@/features/settings/testing` must stay fakes and fixtures only (bindings mocks load it). `xtermFactory`, `diffEditorFactory`, `diffAnnotations` moved to `api/` and `terminalAppearance` to `terminals/domain/` ahead of T95/T99.
- T96: `workContextSource` (a port holding a React hook) sits in projects `ui/stores` — T103 decides its final place. `setLayout` stays in session-sets `ui/actions` (uses layout values).
- T97: `renameActiveSession` kept — F2 uses it (T87 already removed the dead copy); strike it from T97's Do line. `isDangerousLaunch` is used only by its test (T103 knip). `platformImports.lint.test.ts` still has old probe paths (T103). Re-running a codemod map after its files moved corrupts their relative imports — resolve merge conflicts by hand.
- T99: `useLineChanges` still calls `changesApi` from a hook.
- T100: workbench `activeContextOf`/`activeWorktreePaths` stay in `ui/stores` (they use projects and sessions values).
- T98: timeline virtualized past 200 entries (`@tanstack/react-virtual`); above that, a height change at the bottom scrolls to keep the end in view, and Tab reaches only drawn entries. `agentsStore.test.ts` still tests domain run helpers.
- T101/T102: architecture baseline is `[]`. The workspace test (now under workbench) didn't get faster — its cost is the workbench and the userEvent/`settle` harness. T103: the fake pane grid lives in `features/layout/testing.ts` (`installFakePaneGrid`, `FakePaneGrid`, `arrangeFakePanes`).
- T103: some hooks still read through their adapters directly (`useProfilePreview`, `usePullRequests`, `useAgentTranscript`) — allowed by §5 unless the read has its own error handling. Old codemod maps in `scripts/migrate/*.json` kept as history.
- Error convention (B5): an error's `Display` describes only itself; causes travel through `source()`; command errors render the chain with `shared::error_chain`. Error types outside providers/agents/inbox adopt it in T31/T33/T34 and later tasks.

## Execution waves

Phase A first. After A merges, the Rust track (B) and the UI track (C) touch disjoint files and can run
side by side; run them one after the other if you prefer strict phase order. Inside a wave, tasks run in
parallel worktrees; a wave starts when the previous one in its track is merged.

| Wave | Tasks | Notes |
|---|---|---|
| A1 | T1–T11, T13 | all disjoint (T3/T13 both in `crates/runs`, different files) |
| A2 | T12 | after T11 (`ui/runs`) |
| B1 | T14 | alone: lints touch every crate |
| B2 | T15, T16, T17, T18, T19, T20, T25 | root `Cargo.toml`/`Cargo.lock`/`crate_kind.rs` one-liners shared by T16, T18, T19 |
| B3 | T21, T22, T23, T24 | |
| B4 | T26, T27, T28, T29, T30 | one crate group each; own lines in `tauri/src/lib.rs` |
| B5 | T31, T32, T33, T34, T36 | |
| B6 | T35, T37, T38, T39 | |
| B7 | T40, T41, T42, T43 | T40 owns runs/catalog/workflows/assist adapters + wiring |
| B8 | T44, T45, T46 | |
| B9 | T47, T48 | |
| B10 | T49, T50, T51, T52 | merge wiring tasks in order T50, T51, T52 |
| B11 | T53, T54 | |
| B12 | T55 | alone |
| B13 | T56 | alone |
| B14 | T57, T60 | |
| B15 | T58, T62 | |
| B16 | T59, T61 | |
| B17 | T63 | docs |
| C1 | T64, T65, T66 | |
| C2 | T67, T68 | T68 leaves shims |
| C3 | T69, T70 | |
| C4 | T71, T72 | |
| C5 | T73, T74 | T74 owns `PreviewPane.tsx` |
| C6 | T75, T76, T77 | T76 owns `RequestDetail.tsx`; T77 owns `PlansIndexDialog.tsx`, `InboxDialog.tsx` |
| C7 | T78, T79, T80 | |
| C8 | T81, T85 | |
| C9 | T82 | alone |
| C10 | T83 | alone |
| C11 | T84, T86 | T86 owns `app/App.tsx` |
| C12–C18 | T87 → T88 → T89 → T90 → T91 → T92 → T93 | sequential, move-heavy: pure `git mv` commit then imports, codemod shipped; schedule when the integration branch is quiet |
| C19 | T94–T100 | parallel, disjoint features |
| C20 | T101, T102 | |
| C21 | T103 | after T63 (both edit TECHNICAL.md) |

## Appendix 1 — For the security review (not in this plan)
- `process::resolve_on_path` falls back to the app's own `PATH` when the given environment has no variables at all; a T54 test ran the real `claude --version`/`codex --version` once because of it (fixed in the test). Decide whether an empty environment should mean an empty search path.
- R1-21: hook connections are accepted and read one at a time with a 2 s frame budget; a stuck client delays every session (local DoS). Also a robustness issue.
- R2 note / R3-07: `RootAllowList` is fail-open by default and root restriction is a post-construction setter in files, changes, language, pulls, workflows, assist, catalog; a forgotten call serves any absolute path. Proposed: pass `Arc<dyn KnownRoots>` to each `Handlers::new` or default to deny-all.
- R3-37: with no data dir, the login-env cache and preview profiles fall back to predictable shared `/tmp` paths (PATH planting by another local user); the hook socket falls back to `/tmp/ai-sessions-ide-<uid>`.
- R2-05 (side note): the metadata-then-read size check is a TOCTOU; T40's `take(max + 1)` read removes it — the review should confirm.
- R7-26 (part): `SECURITY.md` and a reporting channel for the permission-prompt socket.
- Private references in git history: a UI test path copied from a private repo (a real tracker id plus that repo's folder and file names) lived in `path-text.test.tsx` and `PaneHeader.test.tsx`; fixed in T100, but earlier commits still contain it. Before publishing, scan the full history (ids, names, paths, emails) and decide: rewrite history or publish a fresh squashed history.
- Login-environment cache and preview files fall back to fixed paths in shared `/tmp` when there is no data dir (`login_environment.rs` `environment_cache_path`, `preview_host.rs` `preview_files_dir`); `read_cache` doesn't check owner/mode, so another local user could plant a `PATH`. Use a per-user runtime dir or refuse files not owned by the user / writable by others.

## Appendix 2 — For the publishing step (not in this plan)
- R7-01 `LICENSE` (Apache-2.0); R7-02 `README.md`; R7-26 `CONTRIBUTING.md` (+ `SECURITY.md`).
- R7-04 CI on pull requests and pushes to `main`, shared with `release.yml` through `workflow_call`; R7-28 cargo-machete (with the `proc-macro2` ignore) and R7-29 `cargo deny check bans` in CI; R7-39 `rust-toolchain.toml` or an MSRV job.
- R7-03 (history) and R7-44: rewrite history (squashed initial commit or `git filter-repo --replace-text`, author mailmap). The tree scrub is T18 + T25.
- R7-36 TS formatter (Prettier or Biome) + `format:check`: one repo-wide formatting commit, best when no branch is open.
- R7-38 (release part): `[profile.release] lto = "thin"`, `codegen-units = 1`, `strip = true`, measured.
- R7-43 bundle identifier (`dev.aisessionsides.desktop` looks like a typo and a domain you may not own) and package metadata — before the first public release.
- Whether `.CHANGELOG/` ships publicly (R1-28 option); T60 removes code references to it either way.

## Appendix 3 — Considered and not done
- R7-33 per-module anti-corruption copies (`terminal_ref.rs`, `module_subagent_directory.rs`, `claude_headless`/`codex_exec`): deliberate, kept.
- R4-30 (shortcut part): the shortcut action catalogue stays central in `shared/shortcuts` as pure data; features register handlers only.
- R5-10 (ban `@/bindings` outside api): superseded by the R6 rule — `import type` from bindings is allowed in every layer; value imports only in adapters. Aliases move to `domain/types.ts` in T94–T100.
- R4-04 folder names `application/`/`infrastructure/`: superseded by R6's `domain/adapters/ui`.
- R3-19 (rest): moving the composition root's ~1,900 lines of adapters (updater, preview host, relaunch, instance lock) into crates; T59 scans `tauri/src` with a reduced rule set instead.
- knip, jscpd and dependency-cruiser in the gate: one-off `pnpm dlx` audits only (T67, T103).
- A generic Tauri gateway function in `shared` (R3-12): `shared` must not depend on Tauri; gateways shrink to the subscriber helper plus their mapping.

## Source map (report id → task)
- R1: 01 T15,T26–T30 · 02 T15,T26–T30 · 03 T37,T41 · 04 T47 · 05 T45 · 06 T17 · 07 T53,T54 · 08 T4 · 09 T45 · 10 T62 · 11 T26–T30 · 12 T21,T26–T30 · 13 T15,T26,T27 · 14 T31,T32 · 15 T4 · 16 T53,T54 · 17 T15,T26,T27 · 18 T49 · 19 T49 · 20 T27 · 21 App.1 · 22 T49 · 23 T17 · 24 T16,T45 · 25 T45 · 26 T18 · 27 T58,T61 · 28 T47,T60 · 29 T49 · 30 T15,T26–T30 · 31 T14 · 32 T14
- R2: 01 T3 · 02 T16,T22 · 03 T44 · 04 T3 · 05 T40 · 06 T15,T26–T30 · 07 T38 · 08 T39 · 09 T43 · 10 T46 · 11 T33,T34 · 12 T50,T51 · 13 T23 · 14 T62 · 15 T18,T23,T24 · 16 T42 · 17 T13,T22 · 18 T42 · 19 T38 · 20 T13 · 21 T29 · 22 T50,T51 · 23 T29 · 24 T21 · 25 T17 · 26 T17 · 27 T48 · 28 T13,T40 · 29 T43 · 30 T22,T42 · 31 T14 · 32 T13 · 33 T23,T60 · security note App.1
- R3: 01 T6 · 02 T2 · 03 T5 · 04 T2 · 05 T1 · 06 T55,T56 · 07 App.1 · 08 T16,T22 · 09 T15,T36 · 10 T29,T30 · 11 T21,T26–T30 · 12 T15,T26–T30 · 13 T50–T54 · 14 T59,T63 · 15 T49 · 16 T35 · 17 T58 · 18 T58 · 19 T22,T59,App.3 · 20 T63 · 21 T17 · 22 T52 · 23 T56 · 24 T56 · 25 T14 · 26 T60 · 27 T24 · 28 T35 · 29 T13 · 30 T56 · 31 T48 · 32 T16 · 33 T59 · 34 T59 · 35 T62 · 36 T62 · 37 App.1
- R4: 01 T65 · 02 T88 · 03 T64,T87–T91 · 04 T94–T100,App.3 · 05 T84 · 06 T68 · 07 T69 · 08 T69 · 09 T69 · 10 T11 · 11 T11 · 12 T77 · 13 T77 · 14 T74 · 15 T74 · 16 T66 · 17 T85 · 18 T86 · 19 T65 · 20 T85 · 21 T85 · 22 T99 · 23 T86 · 24 T86 · 25 T88 · 26 T89,T95,T97,T100 · 27 T80 · 28 T99 · 29 T69 · 30 T82,App.3 · 31 T12 · 32 T97,T103 · 33 T88 · 34 T67 · 35 T101,T102 · 36 T67 · 37 T92,T93 · 38 T86 · 39 T95,T99,T100 · 40 T84
- R5: 01 T66 · 02 T70,T71 · 03 T8 · 04 T10 · 05 T68 · 06 T70,T71 · 07 T9 · 08 T94 · 09 T92,T93 · 10 T69,App.3 · 11 T76 · 12 T77 · 13 T76 · 14 T75 · 15 T98 · 16 T84 · 17 T84 · 18 T94 · 19 T77 · 20 T78 · 21 T78 · 22 T78 · 23 T70,T71 · 24 T69 · 25 T69 · 26 T68 · 27 T78 · 28 T65 · 29 T91 · 30 T91 · 31 T12 · 32 T12 · 33 T69 · 34 T70,T71 · 35 T67 · 36 T67 · 37 T69 · 38 T99,T103 · 39 T78 · 40 T63
- R6: S0 T64 · S1 T68,T69 · S2 T72 · S3 T73,T74 (+T75 tokens) · S4 T76,T77,T78 · S5 T79,T80 · S6a T81 · S6b T82 · S7 T83,T84 · S8a T87,T88 · S8b T89,T90 · S8c T91 · S9 T92,T93 · S10a–g T94–T100 · S11 T103
- R7: 01 App.2 · 02 App.2 · 03 T18,T25,App.2 · 04 App.2 · 05 T19,T20 · 06 T7 · 07 T2,T4 · 08 T14 · 09 T14 · 10 T16,T22 · 11 T18,T23,T24 · 12 T18,T23,T24 · 13 T40 · 14 T57 · 15 T63 · 16 T63 · 17 T103 · 18 T63 · 19 T63 · 20 T63 · 21 T63 · 22 T20 · 23 T20 · 24 T63 · 25 T20 · 26 App.1,App.2 · 27 T19 · 28 App.2 · 29 App.2 · 30 T69 · 31 T67 · 32 T38,T43 · 33 App.3 · 34 T14 · 35 T19 · 36 App.2 · 37 T60 · 38 T19,App.2 · 39 App.2 · 40 T67 · 41 T62 · 42 T36 · 43 App.2 · 44 App.2 · 45 T103
