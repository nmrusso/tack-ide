# Tests

## Test Scenarios
One per acceptance line, S1 to S26 for A1 to A26. Each builder fills in the test files of its scenarios.

### S6 (A6) Language-server documentation and terminal hyperlinks
- `apps/desktop/ui/src/features/language/ui/actions/languageExtensions.test.ts`: "language server documentation", hover, completion and link clicks through the client the app builds
- `apps/desktop/ui/src/features/language/adapters/lsp/documentationHtml.test.ts`: the allow-list, element by element
- `apps/desktop/ui/src/features/terminals/adapters/xtermFactory.test.ts`: web links and OSC 8 hyperlinks open in the browser

### S1 (A1)
- `crates/changes/tests/infrastructure/repository_config.rs`: no read runs `core.fsmonitor` (top-level repository, linked worktree, submodule); a bare repository committed inside a clone is not a repository and runs nothing; linked worktrees (of a bare repository too), submodules and a separate git dir are still read.
- `crates/process/tests/bounded_command.rs`: the pins go after the `GIT_CONFIG_COUNT` config already there, and only where asked for.
- `crates/pulls/tests/infrastructure/gh_code_host.rs`: the git `gh` runs does not run `core.fsmonitor`.
- `crates/assist/tests/infrastructure/claude_headless.rs`: the assistant's CLI gets the pins.
- Clean filters, hooks and the fetch of a partial clone's missing objects: S16.

- S7 (A7): `apps/desktop/src-tauri/tests/app/webview_authority.rs` (app commands refused to previews and
  unknown labels from every URL, answered to `main` and `diff`, `pick` still works, with the app's real
  configuration and capabilities on the mock runtime); `apps/desktop/ui/tests/previewPicker.test.ts` (the
  page cannot replace the picker).
- S8 (A8): `apps/desktop/src-tauri/tests/app/navigation_guards.rs` (app, foreign and unparseable URLs for
  each guard, the guard per label); `apps/desktop/src-tauri/tests/app/bundle_config.rs` (CSP directives).

### S2 (A2): a folder swapped for a symlink during a file operation
- `crates/files/tests/infrastructure/swapped_folders.rs`: the swap happens at a named step of the
  production adapters (`OperationStep`), so every run meets it. Save, read, create, rename, move and
  duplicate: nothing outside the root is read, created or changed. Also a file swapped for a link, and
  a rename that never replaces an entry that appears meanwhile.
- `crates/files/tests/infrastructure/trash.rs`: the same for delete, in a child process with its own trash.
- `crates/files/tests/infrastructure/{atomic_save,real_files,real_operations,path_escapes,capped_read}.rs`:
  the legitimate cases stay as they were.

### S3: a server that runs workspace code does not start in an untrusted folder
- `crates/language/tests/application/folder_trust.rs`: untrusted root, the same root once trusted, a server that only reads, a command from Settings.
- `crates/language/src/domain/model/language_server_catalog.rs` (inline): which built-in servers need trust.
- `apps/desktop/src-tauri/tests/app/{folder_trust,language_commands}.rs`: through the app's commands, with a real project, its worktree and a fake server.
- `apps/desktop/ui/src/features/files/ui/components/FilePane.test.tsx`: the notice in the editor (only when untrusted, does not block), trusting from it, cancelling, dismissing, a folder in no project, a trust that cannot be saved.
- `apps/desktop/ui/src/features/language/ui/hooks/useLanguageExtensions.test.tsx`: a document is asked for again when its folder's trust changes, and only then; late answers.

### S4: trust is persisted, inherited by worktrees and can be revoked
- `crates/projects/src/domain/services/folder_trust.rs` (inline): which project decides about a folder.
- `crates/projects/tests/application/folder_trust.rs`: grant, revoke, worktrees, unknown folders, nested projects.
- `crates/projects/tests/infrastructure/folder_trust.rs`: restarts, the migration, a read-only database, a real worktree.
- `crates/language/tests/application/folder_trust.rs`: revoking stops the servers, also one still starting.
- `apps/desktop/ui/src/features/files/ui/components/FilePane.test.tsx`: every open file connects when the trust is given, here or elsewhere, and goes back when it is taken away; the text and its undo history stay.
- `apps/desktop/ui/src/features/language/adapters/lsp/languageConnections.test.ts`: what the server showed goes with the trust; a file still served keeps its plugin.
- `apps/desktop/ui/src/features/projects/ui/components/TrustSettingsPage.test.tsx`, `apps/desktop/ui/src/features/workbench/ui/components/ProjectSettingsDialog.test.tsx`: Project settings → Trust, both ways, and its confirmation.
- `apps/desktop/ui/src/features/projects/ui/hooks/useProjectsEvents.test.ts`: `project-trust-changed` reaches the projects.

### S5: the assistant runs in safe mode in an untrusted folder
- `crates/assist/tests/application/start_assist.rs`: the project context is never loaded there, for both providers.
- `crates/assist/tests/infrastructure/module_wiring.rs`: the arguments a fake CLI receives.

### S14 (A14) One press answers one request the user chose
- `apps/desktop/ui/src/features/inbox/ui/components/Inbox.test.tsx`: "inbox: one press answers one request the user chose": held keys, the opening chord, a request that leaves by itself, separate presses, clicks on a list that moved or just opened
- `apps/desktop/ui/src/shared/shortcuts/keyPress.test.ts`: what counts as a new press, with and without the repeat flag
- `apps/desktop/ui/src/shared/shortcuts/dispatcher.test.ts`: a held close shortcut closes one session
- `apps/desktop/ui/src/features/terminals/ui/stores/terminalPool.test.ts`: a terminal ignores a key held since before it had the keyboard

- S9 (A9): `crates/catalog/tests/infrastructure/linked_definitions.rs`
- S10 (A10): `crates/files/tests/infrastructure/ignore_file_bounds.rs` (in a child process with little address space and a deadline); ordinary rules compared with the `ignore` crate's own reading in `crates/files/tests/infrastructure/ignore_parity.rs`

### S13 (A13) What a permission request shows of what it approves (backend)
- `crates/inbox/tests/application/request_detail.rs`: an unknown field is reported for each typed tool, a Bash call's sandbox and background flags, a notebook edit's cell, mode and source, a value of another type, what a question leaves out
- UI: `apps/desktop/ui/src/features/inbox/ui/components/RequestDetail.test.tsx`: the sandbox warning, notebook edits and deletions, unknown and common fields, the full input and long files opened in place (with the list's pause), the whole "always allow" rule, characters that do not show
- UI: `apps/desktop/ui/src/shared/lib/invisibleCharacters.test.ts`: which characters are marked, and what is left alone

### S15 (A15) Review messages: delimited, bound to the preview, warned about (backend)
- `crates/reviews/src/domain/services/review_composer.rs`: file names, subagent type and description stay inside their spans, a dropped control character cannot close the fence, warnings from the commented lines and from names alone
- `crates/reviews/src/domain/services/markdown_quote.rs`, `invisible_characters.rs`, `quoted_text_scan.rs`: the delimiters, the escapes, and what counts as a reference
- `crates/reviews/tests/application/send_review.rs`: an outdated preview or another note is refused and nothing is sent; the preview reports references and invisible characters
- `crates/reviews/tests/infrastructure/real_modules.rs`: the previewed message reaches the session's CLI
- UI: `apps/desktop/ui/src/features/reviews/ui/components/ReviewBar.test.tsx`: "what was previewed is what is sent" (comments or subject changed while open, an outdated preview), and the warnings, which do not block

### S11 (A11)
- `crates/workflows/tests/infrastructure/profile_files.rs`: outside links, size limit, text only, `/dev/zero`
  (in a child process with a 1 GiB address space and a 60 s timeout), creation through a linked `.tack`
- `crates/workflows/tests/infrastructure/stored_workflows.rs`: export through a linked `.tack`

### S12 (A12)
- `crates/files/tests/infrastructure/watch_limits.rs`: limits, depth, loops, repeated links, folders that appear
  later, removed, renamed and replaced folders, the log line at the limit (small limits)
- `crates/files/tests/infrastructure/watcher.rs`: the file tree follows no link, there before or added later
- `crates/catalog/tests/infrastructure/watching.rs`: the app's limits on a 2,300-folder tree, a loop, linked
  skill folders refreshing live
- `crates/workflows/tests/infrastructure/watching.rs`: the same for artifacts, and a project with 2,300 ticket
  folders followed whole
- `crates/changes/tests/infrastructure/changes_refresh.rs`,
  `crates/projects/tests/infrastructure/worktree_watcher.rs`: git-state and worktree watchers follow no link

Watches are counted through `/proc/self/fdinfo` (`test_support::inotify_watches_in`).

### S16 (A16): what a repository's git config and hooks name, by folder trust
- `crates/changes/tests/infrastructure/repository_config.rs`: filter drivers (clean and process; in included
  and worktree config, with unusual names), a partial clone's missing objects over every transport and a
  submodule's own config run nothing in an untrusted folder and work in a trusted one; hooks never run on a
  read and still run on `git worktree add`; a driver of the user's config runs everywhere; the other
  commands a config can name run on no read; a revoked trust holds from the next read; the git calls trust
  depends on do not ask for it.
- `crates/changes/tests/infrastructure/git_process.rs`: the git calls a status costs, trusted and not.
- `crates/projects/tests/infrastructure/trusted_git_reads.rs`: the same on the real trust rules, with a
  linked worktree, granted and revoked.
- `crates/process/tests/bounded_command.rs`, `crates/pulls/tests/infrastructure/gh_code_host.rs`: no hooks
  and no transports for the git `gh` runs.
- `crates/process/tests/git_restrictions.rs`: what takes each command out: the user's value, or git's default;
  `.gitmodules` on disk, in the index and in the last commit, and what is refused (broken, too long, too many
  submodules, a link).
- `crates/assist/tests/infrastructure/module_wiring.rs`: a fake CLI that runs `git status`, `git log` and
  `git diff`, for both providers: the repository's filter, hook, signature program and textconv, and the
  filter of its submodule (never ignored by its config or by `.gitmodules`), run in a trusted folder only;
  an external diff of the repository's makes `git diff` fail in an untrusted one; with an unreadable git config
  the CLI does not start in an untrusted one.

### S17 (A17) Run configurations of a repository with hostile manifests
- `crates/runs/tests/infrastructure/detection_bounds.rs`: each listing in a child process with a 512 MiB address
  space and a 40 s deadline: repeated, empty, respelled and linked Cargo members, excluded members, very long
  package names, up to 300,000 `**` segments, 200 of them over deep paths (`package.json` and
  `pnpm-workspace.yaml`), thousands of globs, deeply nested values, many large manifests; links out of the root
- `crates/runs/tests/application/detection.rs`: reads counted through the port, the package, byte and listing
  limits with their log line, a realistic Cargo and pnpm workspace listed whole, one scan of a worktree at a time
- `crates/runs/src/domain/model/workspace_glob.rs` (inline): the matcher against its recursive definition, over
  ordinary globs and every short one
- `crates/runs/src/domain/{model/detection_budget,services/cargo_detector,services/workspace_detector,services/run_detector}.rs`
  (inline): each limit, and names that cannot be listed taking nothing from them

### S18 (A18): a read refused for lack of trust
- `apps/desktop/src-tauri/tests/app/changes_commands.rs`: the five commands that read objects reject with
  `needsTrust` in an untrusted partial clone; a damaged repository, and a trusted clone whose remote is
  gone, keep `gitFailed`.
- `crates/workflows/tests/infrastructure/git_worktrees.rs`: the ticket lookup goes on without that read.

In the UI:
- `apps/desktop/ui/src/features/changes/ui/components/ChangesPanel.test.tsx`: why the list, every worktree or the comparison cannot be read, the offer to trust (or the hint in no project), only for `needsTrust`; they are read again when the trust changes, in place, and not for another project.
- `apps/desktop/ui/src/features/changes/ui/components/DiffPane.test.tsx`, `DiffWindow.test.tsx`: the same for the open diff, in its pane and its own window.
- `apps/desktop/ui/src/features/files/ui/components/editor/CodeEditor.test.tsx`: the gutter.

### S19 (A19): a linked `.claude` or `.claude/worktrees`
- `crates/projects/tests/infrastructure/linked_worktree_folders.rs`: a clone that commits either folder as a
  link (to the skills folder of a made-up home, to nothing, or inside the project) gets no worktree, and the
  home and the branches stay as they were; real and missing folders, a root opened through a link and one
  moved behind a link later get it; a folder swapped after the check is reported with where the worktree is.
- `crates/projects/tests/application/project_worktrees.rs`: git is not run through a link; a name held by a
  link to nothing is taken; a worktree reported beside the project is outside it.
- `crates/sessions/tests/infrastructure/linked_worktree_folders.rs`: the same refusal for a new session, in
  both worktree modes, with no session left.
- `crates/sessions/tests/presentation/commands.rs`: the error's message is only the path.
- `apps/desktop/ui/src/features/sessions/ui/components/NewSessionDialog.worktree.test.tsx`: both texts, en
  and es, with the path; `sessionLaunch.test.tsx`: a session refused from the project's menu opens the dialog
  with the reason.

### S20 (A20): artifact listings, plans and task lists
Backend:
- `crates/workflows/tests/application/listing_limits.rs`: a huge current task behind many links, 40 artifacts
  over one folder, long paths, many full files, the plans of many worktrees, copies of one plan in many
  worktrees, a file with very many tasks and one with a huge text, and the number, text and tasks one
  `readTaskLists` answer shares; each cut is said in the answer. Documents are listed without a read, and
  files that cannot be read are one line in the log.
- `crates/workflows/tests/application/read_task_lists.rs`: the batch works out the ticket once, keeps the
  order asked for and leaves out a file that is not its artifact's.
- `crates/workflows/tests/application/read_plan_progress.rs`: the badge's query stops at the first task list
  with a progress and gives the same as the listing.
- `crates/workflows/tests/infrastructure/listing_limits.rs`: the same on disk with real links, files over the
  size limit, a folder with too many files, and what counts as an existing document (FIFO, broken link, link
  out of the root).
- `crates/workflows/tests/infrastructure/ordinary_repository.rs`: 300 plans of 250 tasks and five worktrees:
  badge, panel, task lists and plans index are whole.
- Inline in `crates/workflows/src/domain`: each quantity of the budget, the text clipping, the tasks a list
  keeps and the profile's maximum number of artifacts and pattern length, with the reason it gives.

UI, in `apps/desktop/ui/src/features/workflows/ui`:
- `stores/sessionProgressStore.test.ts`: the badge asks only for the progress; 50 changes during a read give
  one more read after it, also when it fails; a place left and taken again does not read twice at once.
- `stores/artifactsStore.test.ts`: one call for the lists of 500 files, none for a refresh a newer one replaced,
  only the last answer kept, and the places left last kept within a total.
- `components/ArtifactsPanel.test.tsx`: each text in en and es (files missing, tasks missing from a list, lists
  left out, files that could not be read, and told apart when both happen), a cut answer with nothing in it, a
  shortened text with only its mark, long lists in parts, and a plan of 250 tasks whole and without notes.
- `components/PlansIndexDialog.test.tsx`: plans missing, 1,200 plans in parts, 300 whole, and a plan with 3,000
  documents.
- `components/ArtifactsSettingsPage.test.tsx`: the same notes and parts in the preview.
- `apps/desktop/ui/src/app/integration.test.tsx`: the badge is not read again on a status change.

### S21 (A21): text that cannot be rendered, or would take seconds
In `apps/desktop/ui/src`:
- `shared/lib/markdownLimits.test.ts`: every construct that nests or grows fast is above a limit at a size that
  held the window (quotes, lists, emphasis, links, brackets, images, tables, headings, comments, footnotes,
  repeated addresses, escapes, entities, one endless paragraph); realistic documents, long lines, tables and
  code blocks are far below; the limits of one-line texts.
- `shared/ui/organisms/markdown-limits.test.tsx`: above a limit the parser is not called (counted, not timed),
  the whole text shows with its notice and formats again once it is fixed; a text the parser fails on; labels
  build no block; a realistic README, plan and labels against snapshots that the code before the limits also
  passes.
- `shared/ui/atoms/render-boundary.test.tsx`: the fallback next to a sibling, a failure that comes with new
  content, recovery, retry, a fallback that fails; `PlainText` loses and cuts no character.
- `shared/adapters/renderErrorLog.test.tsx`: the log has the kind and the place, not the text.
- `features/layout/ui/components/PartBoundary.test.tsx`: the texts (en and es), Try again, and a dialog whose
  body fails stays open, named and closable.
- `features/layout/ui/components/RightPanel.test.tsx`: starting over, also before the project is known.
- `features/inbox/ui/components/Inbox.test.tsx`: a request that cannot be drawn next to one that is answered;
  the Allow key does nothing on it until it shows.
- `app/markdownSurfaces.test.tsx`: seven places that show such text (opened file, task, document, plans index,
  skill, subagent's message, plan in the inbox): the bad text arrives while the place shows, its sibling stays,
  and the next text is formatted.
- `app/renderErrors.test.tsx`: in the composed app, the changes panel, the file tree, the status bar, a dialog and
  a pane fail alone; the terminal is the same element with the same xterm and the inbox answers; the whole
  window fails and comes back, also with the default side panel; the diff window's fallback.
- `app/main.test.tsx`: the real `main.tsx`, with the Artifacts tab in front and the task file rewritten with nested
  quotes; the window stays, also on a second start that keeps only what was saved.

### S22 (A22): output waits for the page
- `crates/shared/tests/output_flow.rs`: the limit counts bytes and messages, a batch frees the sender, totals
  that repeat, come late or wrap, the process's end, nobody reading, and the registry of channels.
- `crates/terminals/tests/infrastructure/output_waits.rs` (real PTYs, counts of bytes, no timings): a process
  nobody reads stops at the limit while another terminal prints 8 MiB; a slow reader gets every line in
  order, up to the exit; exit, kill and app quit while waiting; a reader that goes away. The reader thread is
  gone each time.
- `crates/sessions/tests/application/attach_session_output.rs`: a reload while the CLI waits (the waiting chunk
  and the recent output reach the new page once), attaching again, a CLI that ended, an unknown session.
- `crates/runs/tests/application/run_outputs.rs`: a run viewed again frees the wait for the view before; its URL
  is found while its output waits; its end.
- `crates/language/tests/infrastructure/unread_messages.rs` (real fake server): a server nobody reads waits and
  loses nothing; stop, quit and another client while it waits; the bridge's own answer never waits.
- `apps/desktop/src-tauri/tests/app/output_flow.rs` (real commands and channels, mock runtime): a flood arrives
  whole as raw bytes, six unread floods stay at their limits while a seventh is read, kill, page gone, and a
  reload followed by `attach_session_output`. Memory: four unread floods in a child process with 1 GiB of
  address space and a deadline.
- `apps/desktop/ui/src/shared/adapters/outputChannel.test.ts`: batches by messages and bytes, each message once,
  a listener that throws, a failed call.
- `apps/desktop/ui/src/features/terminals/ui/stores/terminalPool.test.ts`: output is taken once parsed; that of a
  closed or restarted terminal, of a failed start and of a write that throws is taken too; the limit of what
  waits for a session not known yet.
- `apps/desktop/ui/src/features/sessions/ui/components/sessions.test.tsx`: a reloaded page attaches to the
  running sessions, and not to the one it is just starting.
- `apps/desktop/ui/src/features/language/adapters/languageApi.test.ts`: a server's messages are acknowledged.

### S23 (A23): text pasted into a terminal
In `apps/desktop/ui/src/features/terminals`:
- `domain/pastedText.test.ts`: an end-of-paste marker, other escape sequences, C1 characters, tabs, line breaks
  and ordinary text; and the rules of `PastedText`, checked for every character and against its source, so a
  change there fails here.
- `adapters/xtermPaste.test.ts`, with the real xterm: each paste event is sent once and clean, bracketed and
  plain, on the terminal's input or on the terminal itself; ordinary text is sent as xterm sends it, and so is a
  paste with no text (an image); the webview does not also insert the raw text.

### S24 (A24): hardening before publishing
- Release workflow: no test (it only runs on GitHub). Coverage Notes say what was checked by hand.
- Updater: `apps/desktop/src-tauri/tests/app/updater.rs`: the settings the app writes ask for a signed
  version, and the plugin reads them so.
- The app's data:
  - `crates/storage/tests/private_files.rs`: a data folder, logs, backups and snapshots an older build left
    open are closed; a first start creates the folders private; a link to a file elsewhere changes
    nothing there; a folder in a shared place is never one that was already there.
  - `crates/storage/tests/startup.rs`: a new database, its WAL and its backup are private.
  - `apps/desktop/src-tauri/tests/logging.rs`: the log folder and file, and the file the next day starts.
  - `apps/desktop/src-tauri/tests/instance_lock.rs`: the lock and the folder it creates.
  - `apps/desktop/src-tauri/tests/app/deferred_environment.rs`: without a data dir the login environment is
    used and not cached; `preview_host.rs`: the previews then get a new private folder.
- Hook socket:
  - `crates/providers/tests/infrastructure/hook_listener.rs`: a connection of another user is dropped.
  - `crates/providers/tests/infrastructure/hook_decisions.rs`: a frame repeating a waiting id, from the same
    session and from another, is not awaited and the original is still answered; over the limit of
    waiting hooks the terminal answers, and an answer makes room. Its ids are in no fixed form, so the
    old `tack-hook`'s are still taken.
  - `apps/tack-hook/src/main.rs` (inline): request ids are random and ones the app takes.
- Transcripts: `crates/agents/tests/infrastructure/transcript_reader.rs`: a FIFO and a device are refused at
  once, for the transcript and the launch record; a link is read; a file over 1 GiB is refused; a huge
  line is shown cut and the next ones follow; a page of large lines is shorter and the next continues it.
- Comparing worktrees: `crates/changes/tests/infrastructure/compare.rs`: files of 64 GiB (sparse) are listed
  as modified, added and deleted, without counts.

### S25 (A25): a project that is a folder inside its repository
- `crates/projects/tests/infrastructure/subfolder_project_reads.rs`, the real Project and Changes modules:
  - a partial clone needs trust for a new project in a folder of it; trusting it solves the list, the
    overview, a file at a revision and the base branch, and revoking holds from the next read;
  - with a filter in the repository's own config, an unchanged file is not listed as changed (list, file
    status, gutter lines, overview) while the project is trusted, and is again once revoked;
  - the top of the repository and a sibling folder stay restricted meanwhile; opening the sibling as a
    project and trusting it solves its error;
  - an untrusted repository around a trusted one stays restricted, from its top and from the folder
    between them;
  - from a linked worktree, the overview and both directions of a comparison read the main one with the
    project's trust;
  - a worktree in an untrusted project of its own (open or closed) stays restricted; in a partial clone the
    overview lists the others, and the comparison is solved by trusting it.
- `crates/changes/tests/infrastructure/repository_config.rs`: a trusted folder whose `core.worktree` names
  another repository lends it no trust. `crates/changes/src/domain/model/opened_worktree.rs` (inline).
- `apps/desktop/src-tauri/tests/app/folder_trust.rs`: opening an untrusted project inside a trusted one stops
  the language server running there; closing a project stops those of its worktrees, not its own.
- `crates/runs/tests/infrastructure/preview_files.rs`: a snapshot is 0600 in a folder others can read.
- `crates/changes/tests/infrastructure/git_state_watcher.rs`: a `.git` file that is a FIFO, a link or
  oversized is refused at once.

### S26 (A26): gaps in the UI
In `apps/desktop/ui`:
- `src/features/language/ui/actions/languageExtensions.test.ts`: a hover (each of its forms), a completion's
  documentation and a signature's, with nested quotes or emphasis, show as written; so does one whose parsing
  fails, and the log does not quote it; long documentation is rendered without highlighting its code.
- `src/features/language/domain/documentationLimits.test.ts`: the constructs slow for `marked` are refused, and
  ordinary documentation is not.
- `src/features/inbox/ui/components/Inbox.test.tsx`: `A` and `D` answer nothing while the list cannot be drawn,
  and answer once it is; on a request scrolled out of the list they bring it back first.
- `src/app/renderErrors.test.tsx`: a side panel whose arrangement cannot be drawn offers the default one, which
  draws with the terminal untouched; one tab or another part does not offer it.
- `tests/architecture.test.ts`: every feature's dialog wraps its body in `DialogBoundary`.

## Coverage Notes
The release workflow has not run. Checked by hand: its YAML, each step's shell syntax, the `tauri build` and
`tauri signer sign` options against the installed CLI's help, and the steps that check the tag, the key
id and the signed version and write `latest.json` on made-up files. Not proven: a signature made by the
workflow, the artifacts passed between jobs, and the conditions of the `sign` and `release` jobs.
The peer's user id is checked by telling the listener it belongs to another user: a test cannot connect as one.
How fast WebKitGTK itself reads a flood, how soon its acknowledgements come back and how it slows the timers of
a hidden window are not covered: the tests' page is a thread or jsdom.

Whether a CLI expands an `@path` inside a pasted prompt is not known: the tests cover that it is reported, not what the CLI does.

The hooks newer versions of git read from the config (`hook.<name>`) are turned off in an untrusted folder,
and the Git LFS extensions taken out: the tests check what git and a stand-in driver are told, not those
programs themselves.
The behaviour of WebKitGTK itself (redirects, unparseable URLs) is not covered by headless tests.
How long the Markdown limits, and those of a language server's documentation, let the parser take was measured
in JavaScriptCore outside the repository: no test checks a time.
The moment between the `trash` crate's own canonicalization of a path and its rename is not covered: the
crate has no step to stop at.
Which `paste` events WebKitGTK sends for the middle button, the menu and the keys, and which selection it puts in
them, is not covered by headless tests: they start from the event.
