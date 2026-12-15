# Tests

## Test Scenarios
- S9 (infra) a command in a new session leads it, has no terminal, and is killed with what it started — `crates/process/tests/bounded_command.rs`
- S9 (infra) a command that goes on after its marker is killed, not waited for — `crates/process/tests/bounded_command.rs`
- S9 (infra) the usual folders of programs: the ones that exist, moved by their variable, nvm's default version — `crates/process/tests/bounded_command.rs`
- S9 (root) a login shell that wants the terminal, asks something, never ends, echoes its commands or is slow still gives its environment — `apps/desktop/src-tauri/tests/app/login_environment.rs`
- S9 (root) without an answer or a cache, the usual folders are searched after a short wait, and a late answer is used — `apps/desktop/src-tauri/tests/app/deferred_environment.rs`
- S1 domain: waiting wins over stalled, one of several requests, a request known before its subagent, an ended one waits
  for nothing — `crates/agents/src/domain/model/session_agents/tests.rs`
- S1 domain: which subagents wait, since when — `crates/inbox/src/domain/model/session_requests.rs`
- S1 application: from the request until answered, tool finished, hook gone, subagent or session ended —
  `crates/inbox/tests/application/subagent_waits.rs`
- S2 domain, application: never stalled nor silent while waiting, time counts again from the answer —
  `session_agents/tests.rs`, `crates/agents/tests/application/mark_waiting_agents.rs`
- S1, S5 real modules together: hook → waiting and one notification → answered → running —
  `apps/desktop/src-tauri/tests/app/subagent_requests.rs`
- S5 presentation: once per request, never the main agent's — `crates/inbox/tests/presentation/event_handlers.rs`
- S5 application: named, not while looked at, Claude's later notification of the same prompt left out —
  `crates/sessions/tests/application/notify_session_attention.rs`, `report_session_activity.rs`
- S6 domain, application: a start or a tool start brings it back (cleared too), a late or finished tool does not —
  `session_agents/tests.rs`, `crates/agents/tests/application/resumed_agents.rs`
- S7 (Rust application): the suggested name is the one a nameless session gets; it holds nothing; a malformed project is refused — `crates/sessions/tests/application/suggest_session_name.rs`
- S7 (app): `suggest_session_name` is reachable — `apps/desktop/src-tauri/tests/app/session_commands.rs`
- S7 (UI hook): the name follows the provider and project, a typed or emptied one is never replaced, an untouched one is sent as `null`, a failed query leaves the field empty — `sessions/ui/hooks/useNewSessionForm.test.ts`
- S7 (UI component): it opens selected and typing replaces it; changing the provider does not take the keyboard — `sessions/ui/components/sessions.test.tsx`; the worktree name shown for an untouched name is left to the backend — `NewSessionDialog.worktree.test.tsx`
- S8 (Rust domain): what a model id and name may hold; the documented aliases — `crates/providers/src/domain/model/provider_model.rs`
- S8 (Rust application): aliases then recorded models, each once, at most 50 — `crates/providers/tests/application/list_provider_models.rs`
- S8 (Rust infrastructure): Codex's cache: order, hidden ones, odd entries, missing, malformed, huge, a folder, a FIFO — `crates/providers/tests/infrastructure/codex_model_cache.rs`
- S8 (app): `list_provider_models` is reachable without the CLIs — `apps/desktop/src-tauri/tests/app/provider_commands.rs`
- S8 (UI component): the list, an unlisted current model, Other…, the keyboard, a failed query, Spanish — `providers/ui/components/modelSelect.test.tsx`; in the dialog — `sessions/ui/components/sessionLaunch.test.tsx`; in Settings → Assistant, a refused model included — `settings/ui/components/SettingsDialog.test.tsx`
- S1 (Rust) a request nobody answered in the hook's hour still waits, in the terminal, until its subagent goes on; a killed
  hook settles it — `crates/inbox/tests/application/subagent_waits.rs`, `crates/inbox/src/domain/model/pending_request/tests.rs`
- S1 (UI domain) waiting ones first with their branch; what the subagents do together — `agents/domain/agentRuns.test.ts`
- S1 (UI component) a mark per state, by shape — `agents/ui/components/AgentStatusMark.test.tsx`; the sidebar row's order, words
  and tooltip — `workbench/ui/components/sidebar/SessionSidebar.test.tsx`; the tab's request and no stall warning —
  `agents/ui/components/SubagentsPanel.test.tsx`, `inbox/ui/components/SubagentRequestNotice.test.tsx`; the counter —
  `agents/ui/components/SubagentCounter.test.tsx`
- S3 (UI) every status with every activity of its subagents — `session-status/ui/components/SessionStatusBadge.test.tsx`; the row —
  `SessionSidebar.test.tsx`; pane header and status bar — `workbench/ui/components/workspace.test.tsx`; the palette —
  `workbench/ui/components/palette/CommandPalette.test.tsx`
- S4 (UI domain) what a glance shows whole, and what it cannot — `inbox/domain/shownWhole.test.ts`
- S4 (UI component) the bar: who, what, where, several, only Review, the pause, one answer, the keyboard, an error, Spanish —
  `inbox/ui/components/SubagentRequestBar.test.tsx`; only over the session on screen — `workspace.test.tsx`
- S6 (UI store) a cleared subagent that works again is back and no longer cleared — `agents/ui/stores/agentsStore.test.ts`
- S14 (UI component) the row wraps and the pull request's number never shrinks — `SessionSidebar.test.tsx`
- S10 (root) the app id, the packaged entry and the development entry name the same id; install, remove, refusals — `apps/desktop/src-tauri/tests/app/window_identity.rs`
- S10 (packaging) icon files, sizes, the window's icon — `apps/desktop/src-tauri/tests/app/bundle_config.rs`
- S10 (UI) the mark draws the logo's source; the welcome screen shows it — `shared/ui/atoms/brand-mark.test.tsx`, `projects/ui/components/WelcomeScreen.test.tsx`
- S11 (UI domain): the four groups and their order; one entry per branch, who a click goes to — `pulls/domain/pullRequestOrder.test.ts`, `projectPullRequests.test.ts`
- S11 (UI component): every session's and subagent's, a click and the keyboard, others on the branch, news, loading, empty, each hint, a failed read, Spanish — `pulls/ui/components/PullRequestsPanel.test.tsx`
- S11 (UI): the tab is registered and named in both languages; a saved dock gains it and loses nothing — `workbench/ui/components/rightPanelTabs.test.tsx`, `layout/domain/rightDock.test.ts`
- S12 (Rust domain): how often an ended subagent's branch is asked about, never once settled, work that starts again, a removed worktree — `crates/pulls/src/domain/model/pull_request_tracker.rs`
- S12 (Rust application): tracked but not watched, shared with someone active, working again, cleared, removed — `crates/pulls/tests/application/sync_tracked_worktrees.rs`, `pull_request_for.rs`
- S12 (Rust infrastructure): `gh` from the repository when the worktree is gone — `crates/pulls/tests/infrastructure/gh_code_host.rs`
- S12 (app, real modules, fake `gh`): followed, ended, removed, cleared — `apps/desktop/src-tauri/tests/app/subagent_pull_requests.rs`
- S13 (UI component): copied and announced, a refusal, an address the app would not open — `pulls/ui/components/CopyPullRequestLink.test.tsx`; in the detail and in Changes — `PullRequestDetail.test.tsx`, `PullRequestLine.test.tsx`
- S14 (UI component): the icon and the number are one part, only the review mark gives way — `pulls/ui/components/PullRequestBadge.test.tsx`
- S15 (UI component): the line's CI, number, copy, what is not pushed or not here, how a settled one ended — `pulls/ui/components/PullRequestLine.test.tsx`; the line is above the files, the base branch's field on demand — `changes/ui/components/ChangesPanel.test.tsx`; the review's line — `reviews/ui/components/ReviewBar.test.tsx`
- S15 (UI, whole app): a click on the line opens the PRs tab on that pull request — `app/integration.test.tsx`
- S16 (Rust domain): the refs a branch name stands for, what is refused — `crates/changes/src/domain/model/remote_branch.rs`
- S16 (Rust application): pushed files only, out of date, a host asked before the last push, a rewritten branch, refs that are not here — `crates/changes/tests/application/list_pushed_changes.rs`
- S16 (Rust infrastructure): a real `origin`: local commits and files left out, a push from elsewhere before and after a fetch — `crates/changes/tests/infrastructure/pushed_changes.rs`; `gh`'s head commit — `crates/pulls/tests/infrastructure/gh_code_host.rs`
- S16 (UI store): what is shown stays while it is read again, news gathered, only what is on screen — `changes/ui/stores/pushedChangesStore.test.ts`
- S16 (UI component): the detail's order, checks closed but the failing ones, pushed files and their diff, every way they cannot be told, a removed worktree, Spanish — `pulls/ui/components/PullRequestDetail.test.tsx`; it follows the selection, back to the list, the keyboard, loading, none yet, failures — `PullRequestsPanel.test.tsx`
- S17 (Rust domain): a single set under the session's name, a closed session refused, renamed with its session, a group when saved over — `crates/sessions/src/domain/model/session_set.rs`, `domain/types/session_set_kind.rs`
- S17 (Rust application): that session alone closes, saved first; closed or unknown refused — `crates/sessions/tests/application/session_sets.rs`
- S17 (Rust infrastructure): it survives a restart; nothing closes when it cannot be saved, nothing stays listed when it cannot be closed; sets of before are groups, an unknown kind is skipped — `crates/sessions/tests/infrastructure/sqlite_session_sets.rs`; the column and the migration's checksum — `crates/storage/tests/embedded_migrations.rs`
- S17 (UI component): no question, the list, Undo; asks when working, waiting, a subagent works, no conversation, a comment being written; a refusal leaves it open — `session-sets/ui/components/sessionSets.test.tsx`
- S17 (UI, whole app): from the session's menu and its pane's header — `app/integration.test.tsx`
- S17 (UI): a comment being written is known by its session — `reviews/ui/stores/reviewsStore.test.ts`, `ReviewBar.test.tsx`; a toast's action — `shared/ui/organisms/toaster.test.tsx`
- S18 (Rust application): it comes back as itself beside the open ones, under its new name; a new session while the saved one is open — `crates/sessions/tests/application/session_sets.rs`
- S18 (Rust, real modules): its review comments not sent are there — `crates/reviews/tests/infrastructure/real_modules.rs`
- S18 (UI domain): sets and saved sessions apart; which open session is the saved one — `session-sets/domain/sessionSets.test.ts`
- S18 (UI component): Enter opens it alone, selected; listed until it is back; a conversation that is gone, a CLI that does not start, a refusal: still listed; already open: shown; its fold, order, rename, delete, the same name as a set, the palette, Spanish — `session-sets/ui/components/sessionSets.test.tsx`
- S19 (app): what each tool adds goes, what the user set stays; the login shell starts without it — `apps/desktop/src-tauri/tests/app/launcher_traces.rs`, `login_environment.rs`
- S4 (UI component) no Allow without room for the whole request, before it is measured, or at a press after the pane shrank; it
  comes back with its pause — `inbox/ui/components/SubagentRequestBar.test.tsx`
- S1 (Rust) the hook says its wait ran out, and only then is it believed — `apps/tack-hook/tests/decisions.rs`,
  `crates/providers/tests/infrastructure/hook_decisions.rs`; a hook killed long after its request still settles it —
  `crates/inbox/tests/application/subagent_waits.rs`; a CLI that no longer runs settles all it asked —
  `crates/inbox/tests/presentation/event_handlers.rs`
- S16 (Rust) nothing is fetched in a trusted partial clone — `crates/changes/tests/infrastructure/repository_config.rs`; how a branch
  stands, without its files — `crates/changes/tests/application/list_pushed_changes.rs`; the announcement says why —
  `follow_changes.rs`, `refresh_changes.rs`, `set_base_branch.rs`, `crates/changes/tests/infrastructure/changes_refresh.rs`
- S16 (UI store) not read again for a file being written; never two reads at once — `changes/ui/stores/pushedChangesStore.test.ts`,
  `shared/lib/resource.test.ts`
- S20 (Rust domain): back to the main worktree or to no worktree keeps the worktree it works in, another linked one replaces it,
  a restart or resume keeps it, closing drops it; saved in the snapshot and a set's entry, brought back by both —
  `crates/sessions/src/domain/model/session/tests.rs`
- S20 (Rust application): back and forth between the worktree and the main checkout, a folder of no worktree, another worktree;
  saved for later and back, with it and no hook — `crates/sessions/tests/application/work_attribution.rs`
- S20 (Rust infrastructure): kept across a reopen of the database, NULL once closed; rows of before have none —
  `crates/sessions/tests/infrastructure/sqlite_sessions.rs`; the column and the migration's checksum —
  `crates/storage/tests/embedded_migrations.rs`
- S20 (app, real modules and git): its pull request stays followed while its hooks go back to the main checkout, after a restart
  with no hook, and once its worktree is removed — `apps/desktop/src-tauri/tests/app/pull_requests.rs`
- S20 (UI): the row's mark and the PRs tab's "who works on it" follow the worktree it works in, not its location —
  `sessions/domain/sessionLocation.test.ts`, `workbench/ui/components/sidebar/SessionSidebar.test.tsx`,
  `pulls/ui/components/PullRequestsPanel.test.tsx`

## Coverage Notes
- The bar was rendered in a headless browser in panes of 300x100 to 900x100, in both languages: Allow never shows with part of the
  request cut, and Review is always in sight.
- The terminal keeping its size and the rows at 220, 300 and 400 px were checked in a headless browser: the component tests have no layout.
- S10: the built packages' entries are checked by the release workflow. What the dock draws needs a real desktop session
  (`docs/RELEASING.md`, Manual checks).
- S17, S18: the rows at 220 and 300 px were checked in a headless browser. No real CLI resumed a saved session: the tests use fakes.
