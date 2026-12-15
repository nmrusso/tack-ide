# Integrity cleanup — feature notes

## Context

Seven read-only code-integrity reviews of commit f67ec23 (integration) produced about 300 findings:
R1 Rust core crates, R2 Rust feature crates, R3 the remaining crates + arch-tests + composition root,
R4 UI core, R5 UI features, R6 a target architecture for the UI (atomic design system + hexagonal features,
with an 18-step migration), R7 repo hygiene before open-sourcing. The gate was green on every report;
the findings are real bugs, duplication across modules, async work blocking runtime workers or locks,
errors losing their causes, temporal coupling in wiring, gaps between the architecture guide and what the
arch tests enforce, and documentation drift.

This plan turns them into one ordered backlog: real bugs first, then the Rust building blocks and their
adoption, then the UI migration with the UI fixes folded into the step that touches the same code.

## Goals
- Fix the user-visible bugs: data loss on a failed save, UI freezes from locks held across slow work,
  the run restart race, leaked terminals, the assistant's dead subscription, the artifacts watch that never
  retries, the static plans index, logs lost on exit, stale shortcut tooltips, the flaky hook test.
- One implementation of each repeated building block (process runner, subscriber loop, debounce, periodic
  job, capped read, command error, test helpers) in a place every module can use.
- No blocking work on async runtime workers; no lock held across process spawns, git calls or sleeps.
- Errors keep their cause chain; ids are typed across module boundaries.
- One wiring convention; test seams out of the production contract; one ordered module list in the root.
- Stricter gate: a chosen clippy lint set, new Rust arch rules, a strict UI architecture test and an empty
  duplicate baseline.
- Docs, skills and agent definitions describe the code as it is.

## Non-goals
- Security fixes (Appendix 1 of PLAN.md hands them to the separate security review).
- Publishing work: LICENSE, README, CONTRIBUTING, CI on pull requests, history rewrite, release profile,
  bundle identifier, TS formatter (Appendix 2). The Apache-2.0 `LICENSE` landed during the plan anyway.
- New product features. The only behaviour additions are the ones the spec already requires (plans index
  jump, TECHNICAL §5) and pruning old preview snapshots.
- Moving the composition root's remaining adapters into crates (only the process runner moves).

## Behavior
For the user nothing changes except the bugs disappear: saves are atomic, the UI never freezes while a
language server starts, restart is safe to double-click, memory no longer grows with every terminal, the
assistant and artifacts panels recover after a failure, plans jump to their session, tooltips follow
rebinding, the log has the last lines after quit. Everything else is internal: same commands, same
generated bindings (no task may change `bindings.ts` unless it says so), same UI.

## Acceptance Criteria
- Given an editor save that fails part-way (unwritable temp, I/O error), when it fails, then the file on disk is unchanged. (T1)
- Given a language server being located or started (slow login shell), when another server is sent a message or stopped, then the call returns without waiting for it and the UI does not freeze. (T2)
- Given a run that is restarting, when Restart or Start is pressed again, then the run has exactly one live terminal and none is orphaned. (T3)
- Given a terminal exits, then nothing of it stays in memory (record, output counters) except its id in a bounded set of recent exits, so a late write/resize gets `NotRunning`. (T4, final review)
- Given git (or any blocking port) is slow, then no event handler blocks an async runtime worker; every subscriber's work runs on the blocking pool. (T5, T26–T30)
- Given the app quits or fails at setup, then the last log lines are on disk. (T6)
- Given the providers infrastructure tests run as 6 parallel binaries × 8 rounds, then none fails. (T7)
- Given the assistant's progress subscription failed once, when a new assist starts, then it subscribes again and shows progress. (T8)
- Given the artifacts watch failed, when the user presses Try again, then the watch is retried and live updates resume. (T9)
- Given the plans index, when a plan is selected, then the session working on it is activated, else the plan's documents open. (T10)
- Given a shortcut is rebound, then every tooltip shows the new binding without reopening the view, and an unbound action shows its label only. (T11)
- Given the Rust workspace, then the adopted clippy lint set passes with `-D warnings`, and `#[allow]` without a reason is rejected. (T14)
- Given the Rust workspace, then one implementation each remains of: the bounded child-process runner, the event-subscription loop, the notify debounce thread, the periodic job thread, the capped text read, the command error shape, and the test scratch-dir / `eventually` / isolated-git helpers. (T15–T24, T26–T30, T36, T40, T44)
- Given any module error caused by I/O, storage, a process or a PTY, then its cause chain (`Error::source`) reaches the logged command failure. (T31–T34)
- Given a new module, then the composition root needs one entry in one ordered module list for build, start, page reload and shutdown. (T55, T56)
- Given the Rust arch tests, then they also enforce: tests only in domain, repository ports in domain, sublayer naming, application OS I/O only through ports, cross-module adapters only in `module_*` services, and the composition root. (T58, T59)
- Given the UI, then `apps/desktop/ui/tests/architecture.test.ts` runs strict (no baseline file): rules R1–R10 of TECHNICAL §5; and `tests/duplicates.test.ts` finds no shared 8-line window (no baseline). (T64, T103)
- Given the tracked files, then there are no milestone scaffolding markers, no `.CHANGELOG/` references in code comments, and no real tracker ids. (T18, T25, T60)
- Given the docs (TECHNICAL.md, architecture-guide, module-guide, arch-check, agent definitions), then they match the code. (T20, T63, T103)
- Gate green after every task (skill `arch-check`).

## Key Decisions

### Plan shape
- One plan for all three phases (103 tasks), against create-plan's "about 8 tasks" rule, because the user
  asked for one backlog. Each task is still one subagent brief of at most about a day.
- Phase A is the user's bug list plus two small "correctness" tasks (T12 UI, T13 Rust) collecting cheap
  bugs found elsewhere in the reports; they can move to B/C without consequence.
- After A, the Rust track and the UI track run side by side: they share no files (the only shared file,
  `docs/TECHNICAL.md`, is edited by T63 before T103). Bindings must stay byte-identical in B.
- Report ids are traceability only; every task restates what to do, because the reports live outside the repo.

### Rust building blocks
- **`crates/process`, a new infrastructure kernel** (like `storage`) for the bounded child-process runner,
  `PATH` resolution on the login-shell environment and process-group children. Not `shared`: `shared` is
  held to domain purity and must not use `std::process`. New crate class `ProcessKernel`, rule
  `process-only-in-infrastructure`, and `domain-is-pure` forbids it.
- **In `shared` (std/tokio only, no OS I/O):** the subscriber helper (handlers always run on the blocking
  pool — the single policy that fixes R1-01), `recv_burst`, `PeriodicJob`, `MutexExt::lock_unpoisoned`,
  `Timestamp` helpers (the only epoch-ms → f64 cast), `Debouncer<T>`, the session-id marker and the
  relative/worktree path value objects. No generic Tauri gateway function: `shared` must not depend on Tauri.
- **Command errors:** a `shared::command_error!` macro generating today's `{ kind, message }` structs, so the
  generated TypeScript does not change and the UI guards keep working. `From<ModuleError>` is a pure mapping;
  the failure is reported once at the command boundary.
- **Storage bridge:** `storage::run_blocking` becomes `block_on_storage`, backed by the bridge runtime and a
  reply channel instead of one OS thread per query. `WriteGate` + `classify` replace five copies.
- **Errors:** infrastructure `thiserror` enums with `#[source]` mapped once at the port boundary; domain
  enums carry no stringified I/O; typed ids in not-found variants. `Arc` where `Clone` is required.
- **Unit-struct namespaces become free functions** (idiomatic Rust, following the project's "language
  standards over habits" rule); the naming rule accepts "one main type, or the free functions of one
  stateless concept, per file". T58 also turned every presentation gateway and event handler into module
  functions (`on_x::start`, `x_gateway::start`) instead of allowlisting them; unit structs that implement a
  port or are a CQRS payload stay.
- **Test support:** a dev-only `crates/test-support` crate on `tempfile` (scratch dirs, `eventually`,
  isolated git, migrated database, recording bus, clock helpers). Per-crate test seams sit behind a
  `test-support` cargo feature enabled only from `[dev-dependencies]`. The hook wire constants get an
  equality test, not a new crate (it lives in `apps/aiside-hook/src/main.rs`).

### Wiring
Every module crate exposes one `<Module>Ports` struct (all ports and settings it needs) and one
`build(ports)` that constructs every handler exactly once. Production `new(..)` takes every required
dependency (no silent in-memory default, no post-construction rebuild or setter; the one exception left is
`restrict_roots_to`, handed to the security review). Test defaults for
`Ports`, in-memory repositories used only by tests, test-only constructors and commands re-exported only
for tests live behind `#[cfg(any(test, feature = "test-support"))]`. `lib.rs` re-exports only what other
crates or the app use. In the composition root, an `AppModule` trait (`start`, `release_page`, `shutdown`)
and one ordered module list replace the five hand-maintained places; `collect_commands!` stays a single
invocation grouped by module; modules own their buses.

### Lint set
`[workspace.lints]` keeps `clippy::all` and adds:
- deny: `unwrap_used`.
- warn (the gate's `-D warnings` makes them errors): `dbg_macro`, `todo`, `unimplemented`, `expect_used`,
  `panic` (adopted: the toolchain's clippy supports `allow-panic-in-tests`), `significant_drop_in_scrutinee`,
  `redundant_clone`, `unused_async`, `unnecessary_wraps`, `needless_for_each`,
  `redundant_closure_for_method_calls`, `manual_let_else`, `cast_possible_truncation`, `cast_sign_loss`,
  `cast_possible_wrap`, `float_cmp`, `unchecked_time_subtraction`, `semicolon_if_nothing_returned`,
  `map_unwrap_or`, `or_fun_call`, `default_trait_access`, `equatable_if_let`, `use_self`,
  `match_same_arms`, `needless_collect`, `format_push_string`, `case_sensitive_file_extension_comparisons`,
  `unused_self`, `ignored_unit_patterns`, `needless_pass_by_ref_mut`, `large_stack_frames`,
  `too_many_lines`, `allow_attributes_without_reason`; rustc `unused_qualifications`.
- `clippy.toml` keeps `allow-unwrap-in-tests`/`allow-expect-in-tests` (now meaningful), adds
  `allow-panic-in-tests` and `allow-dbg-in-tests = false`.
- Rejected: `redundant_pub_crate` (contradicts the `pub(crate)` convention), `must_use_candidate`,
  `missing_const_for_fn`, `missing_errors_doc` (contract-level `# Errors` written by hand in T60),
  `needless_pass_by_value` (CQRS payloads by value), `option_if_let_else`, `single_match_else`,
  `significant_drop_tightening` (noisy; `in_scrutinee` catches the real cases), `similar_names`,
  `too_long_first_doc_paragraph` and doc lints, `cast_precision_loss` (centralised in `Timestamp`),
  `unreachable_pub`, `missing_debug_implementations`.

### Rust arch tests
New rules: `tests-only-in-domain` (with sibling `tests.rs` allowed in domain), `repository-ports-in-domain`,
`sublayer-naming`, `application-uses-ports` (OS I/O crates and modules only through ports; same list added
to `domain-is-pure`), `process-only-in-infrastructure`, a `module_*`-adapters-only rule for using another
module's wiring/handlers, and a reduced scan of the composition root. New crate classes: `ProcessKernel`,
`TestSupport` (not scanned), `CompositionRoot`. Each rule ships with a fixture.

### UI target architecture (from R6; as built — TECHNICAL §5 "Frontend architecture" is the reference)
```
ui/src/  bindings.ts · index.css
     app/        composition root (App, main, i18n aggregation + i18next.d.ts, testing/{appBackend, i18n setup}, whole-App tests)
     shared/     ui/{atoms,molecules,organisms,templates} · lib (pure TS) · state (toasts, overlays) · hooks
                 adapters (opener, clipboard, localPreferences, commandError) · i18n (engine + common) · shortcuts
                 testing (setup, jsdom shims, renderApp, settle, mockApi, fakeEvent, paste, resetStores, quietBackend)
     features/<x>/ domain/ · adapters/ · ui/{components,hooks,stores,actions,i18n} · index.ts · i18n.ts · testing.ts
ui/tests/  architecture.test.ts · duplicates.test.ts · platformImports.lint.test.ts · sourceTree.ts
```
Two new features: `layout` (panel widths, dock model, maximize, appearance) and `workbench` (pane grid,
pane headers, document panes, sidebar session list, palette, dock tab catalogue, project settings dialog,
status bar contents, the active work context). `sessions/sets` → `session-sets`, `sessions/status` →
`session-status`. Dependency order (a DAG):
`shared ← settings, language, providers, storage, updates, terminals, layout ← files ← projects ←
session-status ← sessions ← session-sets ← agents, inbox, pulls, resources, catalog, runs, workflows,
changes ← reviews, assist ← workbench ← app`.

Rules enforced by `apps/desktop/ui/tests/architecture.test.ts` (strict, no baseline):
- R1 DS levels: atom uses nothing from `shared/ui`; molecule only atoms; organism atoms/molecules/organisms; template all.
- R2 DS purity: `shared/ui/**` imports only react, radix-ui, lucide-react, cva/clsx/tailwind-merge, cmdk,
  @codemirror/@lezer, react-markdown/remark/rehype, @tanstack/react-virtual, `shared/lib`, `shared/hooks`.
  No `react-i18next` (text comes through props).
- R3 `shared` (its tests and `shared/testing` included) never imports `features/` or `app/`.
- R4 layers in a feature: `domain` → own domain + `shared/lib` (type imports from anywhere; no react,
  zustand, Tauri, i18next values); `adapters` → domain, adapters, `@/bindings`, `@tauri-apps/*`,
  `shared/adapters`, `shared/lib` (no react/zustand); `ui` → domain, adapters, ui, any `shared/*`.
- R5 value imports of `@/bindings` and `@tauri-apps/*` only in `features/*/adapters/**` and
  `shared/adapters/**` (tests too, to mock them); `import type` from bindings allowed everywhere. ESLint
  mirrors this rule, checked by `tests/platformImports.lint.test.ts`.
- R6 between features only public entries `@/features/<x>`; tests may use `@/features/<x>/testing` and
  `vi.mock` of another feature's adapter, and inside that factory `import("<adapter>.fake")` counts as part
  of the mock (widened in T93); `app/i18n` may import `features/<x>/i18n.ts`.
- R7 no cycle between features (SCCs over production imports, type and index imports included).
- R8 `workbench` and `app` are sinks (so only `app/` renders the whole `App`).
- R9 `testing.ts`, `*.fake.ts`, `*.fixtures.ts` imported only by tests or other fakes.
- R10 only `app/`, `features/`, `shared/`, `bindings.ts`, `index.css` under `src/`; `shared/` only its folders;
  a feature only its three entries, `domain/`, `adapters/` and `ui/{…}/`. Every file counts, not only code.
Imports are parsed with the TypeScript compiler API (already a devDependency). The test ran as a ratchet
with `architecture.baseline.json` until T103 deleted it; the 8-line duplicate scan lost its baseline in T89.
**No dependency-cruiser, jscpd or knip in the gate**: one-off `pnpm dlx` audits only (knip once in T103).

### Design-system inventory (R6 §2, used by T73–T82)
- Atoms: the 13 shadcn primitives, PathText, SectionHeading; new Kbd (render part of KeyHint), StatusDot
  (13 inline `size-2 rounded-full` dots), ProgressBar (TaskProgress), Badge (WorkflowProgressBadge,
  SubagentCounter, SessionInboxBadge, PullRequestBadge), LabeledIcon (CatalogKindIcon, DangerousFlag,
  RunningIndicator), Sparkline (scale as a prop), ResizeHandle (merges PanelResizeHandle/ResizableSplit/
  RightPanel/PreviewPane splitters), InlineEditInput (NameInput, reused by SessionRenameInput),
  CommandItem (PaletteItem). FileIcon stays in `files` (286 SVG renames not worth it).
- Molecules: Alert (ChangesErrorMessage, FilesErrorAlert, ProjectErrorAlert, WorkflowErrorNotice + inline
  copies), Notice (StorageReadOnlyBanner, MissingLanguageServerNotice, CliCompatibilityNote, DetectedNote),
  PanelStatus/WatchOffNote, ConfirmDialog (ConfirmDeleteDialog, DiscardChangesDialog), InlineDiff,
  FormField (SettingField `FieldRow`), LabeledSelect (FeaturePicker, TicketPicker), ResizableSplit,
  HighlightedCode, InlineMarkdown, ExternalLink, dialog header/variants, NameField, ErrorLine.
- Organisms: CodeView, Markdown, CommandDialog (palette shell + file finder), DockPanel, StatusBar, Toaster.
- Template: AppShell.
- Stay in their feature: ProviderIcon, WorktreeLabel, StatusLetter, SessionStatusBadge, TaskProgress,
  WorkflowProgressBadge, DiffView, TerminalView, KeybindingRecorder, PanelRail, PanelToggleButton.

### Per-feature split recipe (T94–T100, R6 S10)
Move `ui/<x>/` into `ui/features/<x>/{domain,adapters,ui}`: DTO aliases → `domain/types.ts`; pure `.ts`
from `components/` and pure store logic → `domain/`; `api/` → `adapters/` (adapters lose store imports,
e.g. `diffWindowApi`); fakes → `adapters/*.fake.ts`, fixtures → `domain/*.fixtures.ts`, both re-exported
from `testing.ts`; stores → `ui/stores/`, use cases → `ui/actions/`. Consumers do not change (they import
`@/features/<x>` since T92). Pure `git mv` commit first, then the import rewrite.

### UI decisions folded from R4/R5
- The shortcut action catalogue stays central in `shared/shortcuts` (pure data); features register
  handlers. Dock tabs are registered by the composition.
- Backend events: one `use<Feature>Events()` root hook per feature on `useSubscription`; stores only `apply`.
- Async loading: one `createKeyedLoader`; per-session caches forget closed sessions through one hook.
- Generated bindings stay at `src/bindings.ts`.

### Other
- Real tracker ids become synthetic `ABC-123` / `ABC-1`; this plan does not quote them. History rewrite
  is the publishing step's.
- Code comments point at TECHNICAL.md sections, not `.CHANGELOG/` files.
- execute-plan stops depending on a worktree skill outside the repo; the builders' frontmatter is left
  as is and TECHNICAL §7.2 stops claiming `isolation: worktree` (T20).
- Preview snapshots older than 7 days are pruned at startup (T13).

## Decisions taken during execution
What the code does where it differs from, or refines, the plan above (reasons from the PLAN follow-ups,
the commits and the final review).

### Rust
- **Atomic save falls back to an in-place write** for a file with hard links, another user's file, or one
  whose group the replacement cannot take: `SaveStrategy::choose` (pure) picks `Atomic`, `GroupThenAtomic`
  or `InPlace`, so links, owner and xattrs survive. Failures are injected (`SaveFault`) so a privileged test
  run meets them too.
- **Exited terminals**: records and counters go at exit; a bounded set of recent exit ids keeps a late
  write/resize answering `NotRunning` and a late kill a no-op. The PTY waiter closes the removed PTY after
  releasing the map lock.
- **Language stop-all** closes new starts under the lifecycle lock before waiting (`ShuttingDown`), so no
  open starts a server after "all stopped"; local lock helpers gave way to `MutexExt`.
- **`resolve_on_path`** searches the app's own `PATH` only when the login environment has no `PATH`
  (pulls relies on it; assist's special case is gone). Whether an empty environment should mean an empty
  search path stays with the security review.
- **Login-shell probe**: `BoundedCommand` stops at an end marker and kills the process group only if the
  output is still held open, so programs the shell started in the background survive.
- **`aiside-hook` budget**: test seam `AISIDE_HOOK_BUDGET_MS`, clamped to 100 ms–10 s so the environment
  cannot make the hook hang or give up at once; accepts are bounded.
- **`PeriodicJob::stop_detached`**: the pulls polling job stops without joining, so a slow `gh` never
  delays quitting. Unwatching a projects worktree, in contrast, waits for a report in flight (up to 5 s).
- **Composition root**: `AppModules::of_this_app()` is strict (start fails naming any module not managed;
  test lists stay lenient). Start/shutdown order moved (notifications before projects, hook listener last,
  projects stop watching first); `wiring.rs` is each module's lifecycle entry. Modules own their buses;
  bus accessors return `&dyn EventBus<E>` (a subscribe-only type is a possible follow-up).
- **Failed setup** hides the app's windows before exiting (`AppExit::end_failed_setup`), and `run()`
  returns a failure code instead of exiting the process, so the log guard flushes.
- **Error convention**: an error's `Display` describes only itself; causes travel through `source()`;
  command errors render the chain with `shared::error_chain`.
- **Desktop tests** link into one binary (`tests/app/`) plus separate binaries for process-global state
  (`signals`, `logging`, `watchers_shutdown`, `jobs_shutdown`, `instance_lock`): 28 binaries became 6,
  test executables about a quarter of the size.
- **Planning references**: `.CHANGELOG/` stays in workflows code and test data (the SDD preset reads it in
  users' repos); `arch-tests/tests/no_planning_references.rs` checks comment lines only.
- **Composition-root scan**: its allowed OS adapter files are a fixed list in `composition_root_only_wires.rs`;
  the root's ~1,900 lines of adapters stay there (non-goal).
- Left as is, noted for later: some views still carry the session id as `String` and pulls parses
  `SessionView.id` (logging a malformed one); a failed output-poll write keeps the status in memory until
  the next save instead of rolling back; `visible_entries` lists FIFOs and sockets as files.

### UI
- **Test placement**: tests sit at their feature's boundary with other features' fakes; only `app/`
  renders the whole `App` (`app/integration.test.tsx`, `App.test.tsx`). The generic harness stays in
  `shared/testing` (it knows no feature); the tree tests moved to `apps/desktop/ui/tests/`.
- **Fakes belong to the feature whose port they fake**: the fake pane grid is `layout/testing.ts`
  (`installFakePaneGrid`); `@/features/settings/testing` loads only fakes, fixtures and helpers because
  `@/bindings` mocks load it.
- **Ports filled at run time** sit with their consumers: `projects`' `workContextSource` in `ui/stores`
  (it holds a React hook, so not domain), like `layout`'s pane host (`paneHost`, `openPane`).
- **Hooks may call an adapter** for a subscription or a read feeding one component; a read with its own
  error policy is an action.
- **Type-checking** split into `tsconfig.app.json` (no Node types) and `tsconfig.node.json` (Vite config,
  scripts, tests); ESLint adapter globs are `src/features/*/adapters/**`. Dead exports went after one knip run.
- **Shims**: the design-system and `shared/api` shims were deleted in T103; codemod maps are kept in
  `apps/desktop/ui/scripts/migrate/` as history (re-running a map after its files moved corrupts relative imports).
- **DialogForm**: Enter submits from a radio only; `checkboxesSubmit` opts in (restore and session-set
  dialogs), so Enter on New session's worktree checkbox does nothing.
- **Diff pane focus**: while no diff view shows (loading, notice, error) focusing the pane focuses the
  pane itself.
- **Saved pane layouts without a grid**: `paneLayoutJson`/`applyPaneLayout` read and write the project's
  saved arrangement (`setSavedPaneLayouts`, registered by the workbench at startup).
- **Subagent timeline** is incremental, memoized and virtualized past 200 entries (`@tanstack/react-virtual`).
- **Slow UI tests** paste long input (`shared/testing/paste.ts`) instead of typing it.
- Left as is: an `agents-changed` event after its session closed re-creates a small runs entry;
  `TerminalErrorKind::Internal` has no UI text.

## Risks (outcome)
- **Merge conflicts**: handled with disjoint waves, pure `git mv` commits and shipped codemods; the shims
  they needed are gone.
- **Behaviour drift**: existing tests stayed green per task; arch-reviewer reviewed each wave and the end.
- **Bindings drift**: Phase B left `bindings.ts` byte-identical (bindings test). Parallel worktrees sharing
  one Rust target dir made that test flip between branches; rebuild before the bindings check.
- **Atomic save edge cases**: resolved by the in-place fallback above.
- **`test-support` leaking into release**: checked with `cargo tree -e features` in T50–T54.
- **Spanish triggers**: skill descriptions are English (T20).
