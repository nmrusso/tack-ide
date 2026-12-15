# Integrity cleanup — tests

Every task kept the existing suite green (skill `arch-check`) and added the scenarios below. The test
files are the real paths in the tree after the plan (tests moved during it: desktop tests into
`tauri/tests/app/` plus separate binaries, UI tests to their feature's boundary, UI tree tests into
`uitests/`). Rust unit tests inline in `src/` files are listed by their source file. A scenario with no
test says "not covered" and why.

Path shorthands: `ui/` = `apps/desktop/ui/src/`, `uitests/` = `apps/desktop/ui/tests/`,
`tauri/` = `apps/desktop/src-tauri/`. `{a,b}` lists several files.

## Test Scenarios

### Acceptance lines → scenarios
| Acceptance (feature.md) | Scenarios |
|---|---|
| Failed save leaves the file unchanged | S1.1–S1.4, SR.3 |
| No UI freeze while a language server starts | S2.1–S2.3, SR.2 |
| Restart is race-free | S3.1–S3.3 |
| Exited terminals leave nothing in memory | S4.1, SR.1 |
| No subscriber blocks an async worker | S5.1, S26.1 |
| Last log lines on disk | S6.1–S6.2, SR.5 |
| Hook listener test is stable | S7.1 |
| Assistant re-subscribes | S8.1–S8.2 |
| Artifacts watch retries | S9.1 |
| Plans index jumps | S10.1–S10.3 |
| Tooltips follow rebinding | S11.1–S11.2 |
| Lint set passes | S14.1 |
| One implementation of each building block | S15.*, S16.*, S17.*, S18.1, S22.1, S26.2, S36.1, S40.1, S44.1 |
| Error cause chains reach the log | S31.1–S31.2 |
| One module list in the root | S55.1–S55.2, SR.4, SR.10 |
| New Rust arch rules | S58.1, S59.1 |
| Strict UI architecture and duplicate tests | S64.*, S103.1 |
| No markers, planning references or real ids | S18.2, S25.1, S60.1 |
| Docs match the code | S20.1, S63.1, S103.2 |

### Phase A
| Id | Task | Given / When / Then | Test file(s) |
|---|---|---|---|
| S1.1 | T1 | A save that cannot create its temp file fails; the original bytes are intact | `crates/files/tests/infrastructure/atomic_save.rs` |
| S1.2 | T1 | A file with mode 0640 keeps it after a save | same |
| S1.3 | T1 | Saving through a symlink keeps the link and updates the target | same |
| S1.4 | T1 | The watcher reports a saved file exactly once | same |
| S2.1 | T2 | Calls to server B return while server A is being located | `crates/language/tests/application/lifecycle_lock.rs` |
| S2.2 | T2 | Two concurrent opens of one server start it once; both documents attach | same |
| S2.3 | T2 | A server being ended does not block messages to another | `crates/language/tests/infrastructure/launcher.rs` |
| S3.1 | T3 | Two racing restarts spawn one terminal; the other is refused | `crates/runs/tests/application/restart_race.rs` |
| S3.2 | T3 | A restart in flight refuses Start (and Stop) | same |
| S3.3 | T3 | A Start waiting for its port does not hold the registry | same |
| S4.1 | T4 | An exited terminal is forgotten with its output count | `crates/terminals/tests/application/terminal_exit.rs` |
| S5.1 | T5 | A slow git lookup or watch of root A does not hold up B's changes | `crates/changes/tests/application/{follow_changes,slow_watch}.rs` |
| S6.1 | T6 | The last line is on disk once the logger's guard drops | `tauri/tests/logging.rs` |
| S6.2 | T6 | A failed setup ends `run()` with a failure code instead of exiting | `tauri/tests/logging.rs` |
| S7.1 | T7 | 6 parallel providers infrastructure binaries × 8 rounds → 0 failures | `crates/providers/tests/infrastructure/hook_listener.rs` (the stress run itself is in the task notes) |
| S8.1 | T8 | After a failed `listen`, the next assist listens again and shows progress | `ui/features/assist/ui/stores/assistStore.test.ts` |
| S8.2 | T8 | Events kept for a pending request are dropped when it settles; capped | same |
| S9.1 | T9 | Try again after a failed watch watches again; live updates resume | `ui/features/workflows/ui/stores/artifactsStore.test.ts` |
| S10.1 | T10 | Click or Enter on a plan with a live session activates it and closes the index | `ui/features/workflows/ui/components/PlansIndexDialog.test.tsx` |
| S10.2 | T10 | A plan with no session opens its documents as panes | same |
| S10.3 | T10 | Rows are buttons with accessible names | same |
| S11.1 | T11 | A tooltip follows a rebinding without remounting | `ui/shared/shortcuts/useShortcutTitle.test.tsx` |
| S11.2 | T11 | An unbound action's title is the label alone | same |
| S12.1 | T12 | Checks sharing a name render without a duplicate-key warning | `ui/features/pulls/ui/components/PullRequestSection.test.tsx` |
| S12.2 | T12 | With no session folder, subagent file links open nothing | `ui/features/agents/ui/components/SubagentsPanel.test.tsx` |
| S12.3 | T12 | A validation message re-renders in Spanish after a language switch | `ui/features/runs/ui/components/RunSettingsPage.test.tsx` |
| S13.1 | T13 | A watch change during a sample is not recorded against the new watchers | `crates/resources/tests/application/sampling.rs` |
| S13.2 | T13 | Snapshots older than 7 days are deleted at startup, newer kept | `crates/runs/tests/infrastructure/preview_files.rs` |
| S13.3 | T13 | A multi-section save failing on its second row changes no section | `crates/settings/tests/infrastructure/sqlite_settings.rs` |
| S13.4 | T13 | When the supervisor ends before reaping, the CLI is killed and reaped | `crates/assist/tests/infrastructure/cli_process.rs` |
| S13.5 | T13 | Unwatching a root forgets what its listing returned | `crates/catalog/tests/application/watch_catalog.rs` |

### Phase B
| Id | Task | Given / When / Then | Test file(s) |
|---|---|---|---|
| S14.1 | T14 | The lint set passes with `-D warnings`; `#[allow]` without reason fails | not covered — enforced by clippy in the gate (`Cargo.toml` `[workspace.lints]`, `clippy.toml`), no test file |
| S15.1 | T15 | Subscriber: events in order, lag reported, closed bus ends it | `crates/shared/src/events/event_subscription.rs`, `crates/shared/tests/event_bus.rs` |
| S15.2 | T15 | `on_event` runs off the async workers | `crates/shared/src/events/event_subscription.rs` |
| S15.3 | T15 | A burst holds every event arriving within `max_wait` | same |
| S15.4 | T15 | `PeriodicJob` first tick when asked; stop/drop joins | `crates/shared/src/jobs/periodic_job.rs` |
| S15.5 | T15 | `Debouncer` coalesces a burst; flushes at max delay; stop ends it | `crates/shared/src/debounce/debouncer.rs` |
| S15.6 | T15 | `lock_unpoisoned` after a poison; `Timestamp` saturates and converts | `crates/shared/src/sync/mutex_ext.rs`, `crates/shared/src/time/timestamp.rs` |
| S16.1 | T16 | A command past its deadline is killed with its grandchild; output and status kept | `crates/process/tests/{bounded_command,process_group_child}.rs` |
| S16.2 | T16 | `resolve_on_path` uses the given PATH; non-UTF-8 programs refused | `crates/process/tests/bounded_command.rs` |
| S16.3 | T16 | `process` in application breaks `process-only-in-infrastructure` | `crates/arch-tests/tests/fixtures.rs` |
| S17.1 | T17 | `block_on_storage` from a plain thread and `spawn_blocking`; 1,000 calls keep the thread count | `crates/storage/tests/{block_on_storage,block_on_storage_threads}.rs` |
| S17.2 | T17 | `WriteGate` refuses read-only; `classify` maps read-only/busy | `crates/storage/tests/write_gate.rs` |
| S17.3 | T17 | Migration and backup tests stay green | `crates/storage/tests/{startup,embedded_migrations}.rs` |
| S18.1 | T18 | `isolated_git` commits unsigned despite a global `commit.gpgsign=true` | `crates/test-support/tests/isolated_git.rs` |
| S18.2 | T18 | No hand-rolled scratch/eventually/git helpers or real tracker ids in tests | not covered — one-off grep during the task |
| S19.1 | T19 | An update run rewrites the bindings byte for byte; the stale message names the command | `tauri/tests/app/bindings.rs` |
| S20.1 | T20 | Agent definitions, skills and docs match (no Spanish triggers, `pnpm bindings`) | not covered — docs review by arch-reviewer |
| S21.1 | T21 | A `command_error!` type serializes as `{ kind, message }`; bindings unchanged | `crates/shared/src/commands/command_error.rs`, `tauri/tests/app/bindings.rs` |
| S21.2 | T21 | A failing command logs one failure; mapping alone logs nothing | `crates/resources/tests/presentation/commands.rs`, `tauri/tests/app/command_failure_logs.rs` |
| S22.1 | T22 | Cancelling an assist or stopping a language server kills its process group | `crates/assist/tests/infrastructure/cli_process.rs`, `crates/language/tests/infrastructure/lifecycle.rs`, `crates/process/tests/process_group_child.rs` |
| S22.2 | T22 | `wait_until_none_running` wakes when the last run ends | `crates/assist/tests/application/cancel_assist.rs` |
| S23.1 | T23 | The dogfood test reads a fixture, not the repository's `.CHANGELOG/` | `crates/workflows/tests/infrastructure/dogfood.rs` |
| S24.1 | T24 | pulls tests use changes' exported `FakeGit` | `crates/pulls/tests/application/{pull_request_for,sync_tracked_worktrees}.rs` |
| S25.1 | T25 | No real tracker prefix in tracked files | not covered — one-off grep; `no_planning_references.rs` checks Rust comments only |
| S26.1 | T26–T30 | A slow handler runs off the async workers and delays no other subscriber | `crates/{agents,inbox,projects,pulls,reviews,sessions}/tests/presentation/event_handlers.rs` |
| S26.2 | T26–T30 | No hand-written `recv` loop or `spawn_blocking` in commands; bindings unchanged | `tauri/tests/app/bindings.rs` (the greps were per-task review) |
| S26.3 | T26, T27, T29 | Jobs stop when the app shuts down | `tauri/tests/{watchers_shutdown,jobs_shutdown}.rs` |
| S27.1 | T27 | A slow transcript read of session A does not delay a hook of B | `crates/agents/tests/application/agent_runs.rs` |
| S29.1 | T29 | A burst of session events is one pulls sync | `crates/pulls/tests/presentation/event_handlers.rs` |
| S31.1 | T31–T34 | A port's I/O error is in the module error's `source()` chain | `crates/{agents,assist,catalog,inbox,resources,runs,sessions,terminals,workflows}/tests/application/errors.rs` |
| S31.2 | T31–T34 | A corrupt row is skipped with a typed reason | `crates/sessions/tests/infrastructure/sqlite_sessions.rs` |
| S35.1 | T35 | Reads share one `Arc` of the settings until a save | `crates/settings/tests/application/app_settings.rs` |
| S36.1 | T36 | Each watcher coalesces a burst into one notification | `crates/changes/tests/infrastructure/changes_refresh.rs`, `crates/files/tests/infrastructure/watcher.rs`, `crates/projects/tests/infrastructure/worktree_watcher.rs` |
| S37.1 | T37 | `ActivityTracking` rules | `crates/sessions/src/domain/model/activity_tracking.rs` |
| S38.1 | T38 | Stop, stop-all and restart kill the terminal and go on when the kill fails | `crates/runs/tests/application/runs.rs` |
| S38.2 | T38 | Registry `save`/`find` only inside a transaction | not covered — a compile-time guarantee (the methods exist only on the transaction) |
| S39.1 | T39 | Profile, ticket and feature resolution unchanged; git failures fall back | `crates/workflows/tests/application/{resolve_session_workflow,ticket_detection,list_plans_across_worktrees}.rs` |
| S40.1 | T40 | `read_text_capped` refuses over `max` without reading whole; `visible_entries` sorted; catalog lists from the header | `crates/files/tests/infrastructure/capped_read.rs`, `crates/catalog/tests/infrastructure/catalog_files.rs` |
| S40.2 | T40 | Ignore matchers read HOME/XDG from the given environment only | `crates/files/tests/infrastructure/ignore_matchers.rs` |
| S41.1 | T41 | `SessionPlacement` rules | `crates/sessions/src/domain/model/session_placement.rs` |
| S42.1 | T42 | Workspace walk rules in `WorkspaceDetector` | `crates/runs/src/domain/services/workspace_detector.rs` |
| S42.2 | T42 | Output beyond the limit keeps the tail in one piece | `crates/runs/tests/application/run_outputs.rs` |
| S43.1 | T43 | `ArtifactTarget`, `Worktree::feature_name` | `crates/workflows/src/domain/model/{artifact_target,worktree}.rs` |
| S43.2 | T43 | Parsing a profile returns the document it was built from | `crates/workflows/src/domain/model/workflow_profile.rs` |
| S44.1 | T44 | Overlapping subscribers share one watch; listeners run without the lock | `crates/files/tests/infrastructure/entry_watcher.rs` |
| S45.1 | T45 | Golden launch-options JSON round-trips; older rows load | `crates/sessions/tests/infrastructure/sqlite_sessions.rs` |
| S45.2 | T45 | An output poll with no change writes and publishes nothing | `crates/sessions/tests/infrastructure/sqlite_sessions.rs`, `crates/sessions/tests/application/track_session_output.rs` |
| S45.3 | T45 | A non-UTF-8 cwd is refused at the storage edge | `crates/sessions/tests/infrastructure/sqlite_sessions.rs` |
| S46.1 | T46 | One path normalization (`.`, `..`, control characters) | `crates/shared/tests/paths.rs` |
| S47.1 | T47 | One `SessionId`; no string round-trips between modules | not covered — one-off grep (some views still carry `String`, see feature.md) |
| S48.1 | T48 | No unit struct used only as a namespace | `crates/arch-tests/tests/{fixtures,real_tree}.rs` (`sublayer-naming`, from T58) |
| S49.1 | T49 | `ClaudeTool::from_name` covers every former literal | `crates/providers/src/domain/types/claude_tool.rs` |
| S49.2 | T49 | Live checks use `is_live()` (the agents query can no longer fail) | `crates/agents/tests/application/find_session_agents.rs` |
| S49.3 | T49 | An inbox update that changes nothing publishes nothing | `crates/inbox/tests/application/unchanged_requests.rs` |
| S50.1 | T50–T54 | No `test-support` feature in the app's release tree | not covered — `cargo tree -e features` check in the task notes |
| S50.2 | T50–T54 | Removed constructors and re-exports are gone | not covered — compile and grep during the tasks |
| S55.1 | T55 | Modules start, release the page and shut down in list order | `tauri/tests/app/app_modules.rs` |
| S55.2 | T55 | Watchers-shutdown and page-reload tests green | `tauri/tests/watchers_shutdown.rs`, `tauri/tests/app/webview_reload.rs` |
| S56.1 | T56 | Building language handlers starts no check; the job stops at shutdown | `crates/language/tests/infrastructure/unused_server_check.rs`, `tauri/tests/app/language_shutdown.rs` |
| S57.1 | T57 | Desktop tests in one binary; size/time recorded | not covered — a measurement (numbers in PLAN.md follow-ups) |
| S58.1 | T58 | One fixture per new rule breaks it; sibling `tests.rs` in domain accepted | `crates/arch-tests/tests/fixtures.rs` |
| S59.1 | T59 | `module_*` wiring rule, unreadable folder, composition-root fixture | `crates/arch-tests/tests/fixtures.rs` |
| S60.1 | T60 | No scaffolding markers, ids or planning pointers in comments | `crates/arch-tests/tests/no_planning_references.rs` (comment lines only: `.CHANGELOG/` stays in workflows data) |
| S61.1 | T61 | Moved tests still run (count unchanged) | not covered — count compared once during the task |
| S62.1 | T62 | Hook wire constants equal the app's; no sleeps as synchronization | `apps/aiside-hook/src/main.rs` (the sleep removal was a grep) |
| S63.1 | T63 | TECHNICAL and architecture-guide match the code | not covered — docs review by arch-reviewer |

### Phase C
| Id | Task | Given / When / Then | Test file(s) |
|---|---|---|---|
| S64.1 | T64 | Fixture imports breaking R1–R10 are each reported | `uitests/architecture.test.ts` |
| S64.2 | T64 | Baseline ratchet and `UPDATE_ARCH_BASELINE=1` | not covered — obsolete: T103 removed the baseline (the test is strict) |
| S64.3 | T64 | Duplicate scan of 8-line windows | `uitests/duplicates.test.ts` |
| S65.1 | T65 | App and panes re-render only where state changed; the inbox ignores unrelated session changes | `ui/app/app.render.test.tsx`, `ui/features/inbox/ui/components/InboxDialog.render.test.tsx` |
| S66.1 | T66 | Event hooks unsubscribe even when `listen` resolves after unmount; ref-counted variant listens once | `ui/shared/hooks/useSubscription.test.ts`, `ui/app/featureEvents.test.ts` |
| S67.1 | T67 | Shared harness; no `Promise.resolve()` loops; no canvas warnings | not covered — grep; the canvas stub sits in `ui/shared/testing/setup.ts` |
| S68.1 | T68 | `isCommandError` accepts only known kinds; unknowns map to `unexpected` | `ui/shared/adapters/commandError.test.ts` |
| S68.2 | T68 | Pulls error kinds translate | `ui/features/pulls/ui/components/PullRequestSection.test.tsx` |
| S69.1 | T69 | Path helpers, formatters, `formatList`, `pickOption` | `ui/shared/lib/{paths,format,list}.test.ts` |
| S69.2 | T69 | ESLint rejects a component value-importing the bindings | `uitests/platformImports.lint.test.ts` |
| S70.1 | T70 | `createKeyedLoader`: latest answer, dedupe, load states | `ui/shared/lib/resource.test.ts` |
| S70.2 | T70 | Closing a session clears agents, reviews, catalog and workflows entries | `ui/features/agents/ui/stores/agentsStore.test.ts`, `ui/features/reviews/ui/stores/reviewsStore.test.ts`, `ui/features/catalog/ui/stores/catalogStore.test.ts`, `ui/features/workflows/ui/stores/artifactsStore.test.ts`, `ui/shared/lib/sessionClosed.test.ts` |
| S71.1 | T71 | Same for pulls/settings/storage; `resetStores()` restores initial state | `ui/shared/testing/resetStores.test.ts`, `ui/features/pulls/ui/stores/pullsStore.test.ts`, `ui/features/settings/ui/stores/appSettingsStore.test.ts`, `ui/features/storage/ui/stores/storageStore.test.ts` |
| S72.1 | T72 | Moved atoms satisfy R1/R2 | `uitests/architecture.test.ts` (the shim half is obsolete: shims deleted in T103) |
| S73.1 | T73 | Each new atom renders its variants and accessible name | `ui/shared/ui/atoms/{badge,command-item,inline-edit-input,kbd,labeled-icon,progress-bar,sparkline,status-dot}.test.tsx` |
| S74.1 | T74 | Splitter keys, bounds, ARIA, reset; losing the pointer ends the drag | `ui/shared/ui/atoms/resize-handle.test.tsx` |
| S75.1 | T75 | Tokens for light and dark; no raw status palette classes | `ui/app/appStyles.test.ts` |
| S76.1 | T76 | PanelStatus states and retry; InlineDiff announces added/removed | `ui/shared/ui/molecules/{panel-status,inline-diff}.test.tsx` |
| S77.1 | T77 | Enter on a radio submits; async submit busy/error/close; focus returns | `ui/shared/ui/molecules/dialog-form.test.tsx`, `ui/shared/hooks/{useAsyncSubmit,useReturnFocus}.test.tsx` |
| S78.1 | T78 | Debounced request drops stale answers; "Copied" resets; errors per field | `ui/shared/hooks/{useDebouncedRequest,useCopyToClipboard,useFieldErrors}.test.tsx` |
| S79.1 | T79 | Markdown and code view open links through the injected handler | `ui/shared/ui/organisms/{markdown,code-view}.test.tsx` |
| S80.1 | T80 | Palette and file finder: filter, arrows, Enter, Esc | `ui/shared/ui/organisms/command-dialog.test.tsx`, `ui/features/workbench/ui/components/palette/CommandPalette.test.tsx`, `ui/features/files/ui/components/FileFinderDialog.test.tsx` |
| S81.1 | T81 | Layout stores load and save their persisted shapes, older ones included | `ui/features/layout/ui/stores/persistedShape.test.ts` |
| S82.1 | T82 | The dock shows the registered tabs; AppShell slots render | `ui/features/layout/ui/components/RightPanel.test.tsx`, `ui/shared/ui/organisms/dock-panel.test.tsx`, `ui/shared/ui/templates/app-shell.test.tsx`, `ui/app/rightPanelDock.test.tsx` |
| S83.1 | T83 | Nothing imports `app/`; `shared/testing` imports no feature | `uitests/architecture.test.ts` (R3, R8) |
| S84.1 | T84 | en and es have the same keys per feature; provider names from one key | `ui/app/i18n/i18n.test.ts` |
| S85.1 | T85 | Sidebar order follows a project reorder | `ui/features/sessions/ui/stores/sessionsStore.test.ts`, `ui/features/workbench/ui/components/workspace.test.tsx` |
| S86.1 | T86 | `focusAfterMenu` leaves the keyboard to an open dialog | `ui/features/sessions/ui/components/sessions.test.tsx` (the dialog case; palette, finder and settings are not tested one by one) |
| S87.1 | T87 | A run pane opens through `openPane`; kinds register and release | `ui/features/workbench/ui/components/paneKinds.test.tsx` |
| S88.1 | T88 | Layout model operations without React/dockview | `ui/features/workbench/domain/layoutModel.test.ts` |
| S89.1 | T89 | Sidebar, palette sections and shortcut sheet behave as before | `ui/features/workbench/ui/components/sidebar/SessionSidebar.test.tsx`, `ui/features/workbench/domain/paletteSections.test.ts`, `ui/features/workbench/ui/components/ShortcutSheet.test.tsx` |
| S90.1 | T90 | Side panels follow the context passed to them when sessions switch | `ui/features/workbench/ui/components/rightPanelTabs.test.tsx` |
| S91.1 | T91 | No feature cycle; review slots in the diff; `sendToSession` types without submitting | `uitests/architecture.test.ts` (R7), `ui/features/reviews/ui/components/diffReview.test.tsx`, `ui/features/sessions/ui/actions/sendToSession.test.ts` |
| S92.1 | T92 | No production deep cross-feature import | `uitests/architecture.test.ts` (R6) |
| S93.1 | T93 | Tests import only public entries or `testing.ts`; fakes only by tests | `uitests/architecture.test.ts` (R6, R9) |
| S94.1 | T94–T100 | No legacy folder; layer rule clean | `uitests/architecture.test.ts` (R4, R10) |
| S94.2 | T94 | The UI language changes through app settings only | `ui/features/settings/ui/components/LanguageSelect.test.tsx` |
| S98.1 | T98 | Appending transcript lines keeps the existing entries (memo) | `ui/features/agents/domain/transcriptTimeline.test.ts`, `ui/features/agents/ui/components/SubagentView.test.tsx` |
| S99.1 | T99 | A pop-out failure records a kind the UI translates | `ui/features/changes/ui/actions/diffWindow.test.ts` |
| S101.1 | T101, T102 | Only `app/` renders the whole `App` | `uitests/architecture.test.ts` (R8; run times are in the task notes) |
| S103.1 | T103 | No baseline file, strict and green; R10; duplicates strict | `uitests/{architecture,duplicates}.test.ts` |
| S103.2 | T103 | TECHNICAL §5 and the guides' frontend sections match the code | not covered — docs review by arch-reviewer |

### Final review fixes
| Id | Given / When / Then | Test file(s) |
|---|---|---|
| SR.1 | A late write/resize on an exited terminal gets `NotRunning`, kill is a no-op; only the latest exits are remembered | `crates/terminals/tests/application/terminal_exit.rs` |
| SR.2 | An open after stop-all began starts no server; a start in flight is waited for and stopped | `crates/language/tests/application/stop_all_language_servers.rs` |
| SR.3 | `SaveStrategy` picks atomic, group-then-atomic or in place; hard links and another user's file keep their inode | `crates/files/tests/infrastructure/{save_strategy,atomic_save}.rs` |
| SR.4 | `of_this_app()` starts none when a module is not managed | `tauri/tests/app/app_modules.rs` |
| SR.5 | A failed setup hides the windows before the app exits | `tauri/tests/logging.rs` |
| SR.6 | Output complete at its marker kills the group only while a helper holds it open | `crates/process/tests/bounded_command.rs` |
| SR.7 | An environment without `PATH` falls back to the app's own | `crates/process/tests/bounded_command.rs`, `crates/pulls/tests/infrastructure/gh_code_host.rs` |
| SR.8 | The hook budget override stays within 100 ms–10 s | `apps/aiside-hook/src/main.rs`, `apps/aiside-hook/tests/forward.rs` |
| SR.9 | Stopping pulls polling does not wait for a refresh under way | `crates/pulls/tests/application/pull_request_polling.rs`, `crates/shared/src/jobs/periodic_job.rs` |
| SR.10 | The exit stops every module's jobs with the app still alive | `tauri/tests/jobs_shutdown.rs` |
| SR.11 | Enter on a checkbox does nothing unless `checkboxesSubmit` | `ui/shared/ui/molecules/dialog-form.test.tsx`, `ui/features/sessions/ui/components/NewSessionDialog.worktree.test.tsx`, `ui/features/session-sets/ui/components/sessionSets.test.tsx` |
| SR.12 | Focusing the diff pane with no diff view shown focuses the pane | `ui/features/changes/ui/components/DiffPanes.test.tsx` |
| SR.13 | With no grid mounted, pane layout ports read and write the saved arrangement | `ui/features/layout/ui/stores/panePorts.test.ts`, `ui/features/workbench/ui/components/workspace.test.tsx` |

## Coverage Notes
- Not covered by a test: gate, docs-review, grep and measurement scenarios (S14.1, S18.2, S20.1, S25.1,
  S38.2, S47.1, S50.1, S50.2, S57.1, S61.1, S63.1, S67.1, S103.2) and the obsolete S64.2.
- Timing-sensitive scenarios (S2.1, S3.3, S5.1, S27.1) use barriers and generous bounds, never fixed sleeps.
- UI moves (T72, T81–T100) are proven by the strict architecture test plus the moved tests passing.
