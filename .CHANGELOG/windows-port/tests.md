# Tests: Tack IDE on Windows

## Test Scenarios
- S1 CI — the gate on windows-2022 and ubuntu; Unix-only tests gated by name; shell-script fakes replaced by small Rust fake binaries.
- S2 infrastructure (crates/process, crates/terminals) — a session with a grandchild: after stop, the job object holds no process; spawns use CREATE_NO_WINDOW.
- S3 infrastructure (hook) — a frame over the pipe from the same user is accepted; another user's is refused; tack-hook.exe found next to the app.
- S4 infrastructure (environment) — `claude` resolves to claude.cmd through PATHEXT; `Path` and `PATH` read alike.
- S5 domain + UI — paths differing only by case or separator compare equal; documentUri for C:\ is file:///c%3A/… as language servers expect.
- S6 app — the main window's origin http://tauri.localhost is allowed, any other refused.
- S7 infrastructure (resources) — the Windows adapter reports a child's CPU and memory.
- S8 CI (release.yml) — the Windows job checks the installer holds tack-hook.exe and latest.json has windows-x86_64.
- S1 CI (`.github/workflows/ci.yml`, windows-2022) — the whole gate (fmt, clippy, every test, UI) runs on Windows; what needs Unix is ignored there by name with its reason, every one listed below. The shell-script fakes stay until T4 replaces them.
- S1 test-support (`crates/test-support/fakes`, `tests/process.rs`) — the shell-script and Python fakes are gone: one Rust fake program plays every role on every OS, found by its bare name on a search path.
- S4 infrastructure (`crates/process/tests/bounded_command.rs`) — on Windows a bare name resolves through `PATHEXT` in the first folder that has it (`claude` → npm's `claude.cmd`), `.exe` before `.cmd` in one folder, never an extensionless file or a `.ps1`; `Path` in any case; a batch file gets `&` and `"` as text; Claude Code's and npm's folders are among the usual ones; the default shell is PowerShell. `PATHEXT` keeps only what can be started, in its order (every OS).
- S4 infrastructure (`crates/providers/tests/infrastructure/path_binary_locator.rs`, `crates/assist/tests/infrastructure/*`, `crates/pulls/tests/infrastructure/gh_code_host.rs`, `crates/changes/tests/infrastructure/git_process.rs`, `crates/language/tests/infrastructure/*`) — claude, codex, gh, git and a language server are found and run on Windows as on Unix (fake programs). The PTY ones (`crates/sessions/tests/infrastructure/real_session.rs`, `crates/terminals/tests/infrastructure/real_pty.rs`, `crates/runs/tests/infrastructure/real_modules.rs`) are ported too but wait for a ConPTY process to end, which hung on the runner: T2's.
- S4 infrastructure (`crates/terminals/tests/infrastructure/real_pty.rs`) — a batch file is not started in a PTY with an argument `cmd.exe` would run (`&`, `%PATH%`, a JSON with quotes); the tests of Windows' default shell in ConPTY and of a program's arguments, environment and folder there are written, ignored on Windows until T2 (a PTY process's end hung on the runner).
- S4 unit (`crates/shared/src/environment/variable_name.rs`) — variable names in any case on Windows only.
- S4 app (`apps/desktop/src-tauri/tests/app/login_environment.rs`, `launcher_traces.rs`) — the app's environment with the usual folders searched (Windows' user environment); on Windows `cargo run` and a package script leave nothing of theirs on `Path`.
- S2 infrastructure (crates/process/tests/process_group_child.rs) — a child's grandchild is in its job object; killing the group ends both; a child that exits leaves its grandchild running and the job let go; a bounded command runs without a console window (`GetConsoleWindow` is 0).
- S2 infrastructure (crates/process/tests/process_table.rs) — a session's members are the leader and its descendants; a running process is running and an ended one is not; a process's folder is where it moved.
- S2 infrastructure (crates/terminals/tests/infrastructure/shutdown.rs) — killing every terminal ends the shell and the job it started; a shell exiting by itself takes its background job with it; killing twice kills nothing the second time.
- S2 app (apps/desktop/src-tauri/tests/app/relaunch.rs) — a relaunch waits for the previous process to exit, and gives up after its timeout.
- S3 infrastructure (crates/providers/tests/infrastructure/hook_listener.rs, hook_decisions.rs, claude_hook_contract.rs, codex_notify_contract.rs) — frames over the pipe become activity, in order; another user's connection is dropped unread; bad frames are dropped; a slow or silent client holds nobody; a live listener's name is not taken over; stop ends it; a permission request waits for the app's decision, is answered once, is reported closed (cut or ran out) when the hook goes away first; stop releases it.
- S3 infrastructure (crates/providers/tests/infrastructure/hook_pipe.rs, Windows only) — the app's pipe has a name of its own each start.
- S3 domain (crates/providers/src/domain/services/launch_plan/tests.rs, activity_hook.rs) — without a shell, Claude's hook settings give the program and `args: ["claude"]` apart (Windows' form); backslashes survive POSIX single quoting.
- S3 end to end (apps/tack-hook/tests/forward.rs, decisions.rs) — the real `tack-hook.exe` forwards Claude and Codex payloads to a fake app and to the real listener, gives up within its budget, waits for a decision and hands it to Claude; on Windows it sends nothing without `TACK_HOOK_SOCKET`.
- S3 app (apps/desktop/src-tauri/tests/app/activity.rs) and sessions (crates/sessions/tests/infrastructure/activity_mapping.rs) — `tack-hook.exe` is found next to the app; frames through the real listener become session activity. The six activity_status.rs tests also need a fake Claude that runs on Windows, so they wait for T4.

- S6 app (apps/desktop/src-tauri/tests/app/navigation_guards.rs, webview_authority.rs, bundle_config.rs) — the bundle's origin is `http://tauri.localhost` on Windows and `tauri://localhost` elsewhere; each origin allows its own pages and no other's, no other port or host; the guard of this build allows the URL Tauri loads the UI from; a main webview on another platform's origin calls no app command; no window sets `useHttpsScheme`; every app-IPC test sends this platform's origin.
- S7 infrastructure (crates/resources/tests/infrastructure/live_process_stats.rs, sampling_job.rs) — on Windows through `sysinfo`: this process with its memory; its CPU time between PowerShell's `TotalProcessorTime` before and after; a busy `cmd.exe` child in its tree with CPU and private bytes; an ended or killed-but-unwaited child is gone; the job samples while watched.
- S6 infrastructure (crates/files/tests/infrastructure/explorer_reveal.rs, Windows only) — reveal runs Explorer with `/select,"<path>"` as Windows hands it to the program (a batch file records `%*`: a name with a space and commas, the root), never a `\\?\` path; an Explorer that cannot run is a reveal error; nothing outside the root is revealed.
- S6 infrastructure (crates/files/tests/infrastructure/trash.rs, Windows CI only, `TACK_TEST_REAL_TRASH=1`) — a file, a folder and a link go to the Recycle Bin, the link's target untouched; the root and what is outside it are refused.
- S8 app (apps/desktop/src-tauri/tests/app/bundle_config.rs) — the Windows installer installs for the current user (`installMode` `currentUser`) and fetches the WebView2 bootstrapper only when WebView2 is missing (`downloadBootstrapper`, silent); the `.ico` is in the icon list.
- S8 app (apps/desktop/src-tauri/tests/app/stage_tack_hook.rs) — a Windows build stages `tack-hook.exe` as `binaries/tack-hook-x86_64-pc-windows-msvc.exe`, the bundler's name, and nothing without `.exe`.
- S8 app (apps/desktop/src-tauri/tests/app/updater.rs) — an executable the NSIS installer installed updates in-app, one with no bundle or an `.msi`'s does not; with the build's settings the updater is on there; `latest.json` offers `windows-x86_64-nsis` and `windows-x86_64` the installer with its signature.
- S8 app (apps/desktop/src-tauri/tests/app/relaunch.rs) — after the shutdown an update's installer runs instead of a relaunch, restarting the app only when a restart was asked; without one a restart relaunches the app.
- S8 CI (.github/workflows/windows-bundle.yml, via windows-preview.yml on a branch push and release.yml on a tag) — the installer is built; run silently (`/S`) it puts `tack-ide.exe` (marked `__TAURI_BUNDLE_TYPE_VAR_NSS`, so the updater asks for `-nsis`), `tack-hook.exe` and `uninstall.exe` in `%LOCALAPPDATA%\Tack IDE`, registers Tack IDE with the version under `HKCU`, nothing under Program Files; its silent uninstall removes the programs and the registration. The release's `latest.json` must name `windows-x86_64` and `windows-x86_64-nsis`.
- S5 kernel (`crates/shared/tests/paths.rs`, `crates/shared/src/paths/path_comparison.rs`) — on Windows `c:/work/app`, `\\?\C:\work\app` and `C:\work\app\` are one `AbsolutePath` key (`C:\work\app`); `\work\app` and `C:work` are not absolute; a relative path resolves with the system's separators; on Windows `..\x` climbs (refused), `src\ui` is `src/ui` and a `:` is refused; two paths are the same file or one is within the other regardless of case and separators on Windows, exactly elsewhere.
- S5 every module's tests (files, changes, projects, worktrees, workflows, catalog, providers, pulls, reviews, assist, runs, terminals, language, sessions, the app) — the same scenarios as on Linux with roots of this system (`test_support::abs`: `C:\work\app` on Windows) and scratch folders without `\\?\` (`dunce`): git runs in them, worktrees, trust and known roots compare as Windows does.
- S5 UI (`shared/lib/paths.test.ts`, `shared/adapters/hostPathStyle.test.ts`, `shared/ui/atoms/path-text.test.tsx`) — WebView2's user agent gives the Windows style; on Windows drives and shares are roots, paths join with `\` (a backend `/`-relative path included), `..` stops at the drive, `isInside`/`relativeTo`/`isSamePath`/`renamedPath` ignore case and separators, relative paths come out `/`-separated; a long Windows path is cut at its backslashes; on Linux a backslash is part of a name and case matters.
- S5 UI (`features/language/domain/documentUri.test.ts`) — on Windows `C:\work\my app\main.ts` is `file:///c%3A/work/my%20app/main.ts`, and `file:///c%3A/…`, `file:///C:/…`, `file:///c:/…` read back as `C:\…`; a share is the URI's host; a server's URIs (keys included) are rewritten to the editor's spelling; elsewhere messages are untouched.
- S5 app (`apps/desktop/src-tauri/tests/instance_lock.rs`, `legacy_data.rs`) — the lock file is read once let go (Windows refuses reading a locked file); the old build's folders move on Windows with its lock let go first, and nothing moves while it is held.

## Ignored on Windows
Every one is `#[cfg_attr(not(unix), ignore = "Windows port Tn: …")]` (or `"Unix only: …"`), so
`cargo test` on Windows prints its name and reason; `grep -rn 'Windows port T5'` lists a task's. A task
un-ignores its own when it lands. Compiled only on Unix (they cannot compile on Windows; reason in a
comment): `crates/providers/tests/infrastructure/hook_socket_files.rs` (the socket file's modes, a stale
socket, its folder: a pipe has none), `apps/desktop/src-tauri/tests/signals.rs` (Unix signals, stays).
Compiled only on Windows: `crates/providers/tests/infrastructure/hook_pipe.rs`, `crates/files/tests/infrastructure/explorer_reveal.rs`.

### T2 (processes: job objects, signals): 51
- apps/desktop/src-tauri/tests/app/language_shutdown.rs (1)
- apps/desktop/src-tauri/tests/app/relaunch.rs (3)
- apps/desktop/src-tauri/tests/app/shutdown.rs (3)
- crates/assist/tests/infrastructure/claude_headless.rs (2)
- crates/assist/tests/infrastructure/cli_process.rs (1)
- crates/assist/tests/infrastructure/codex_exec.rs (1)
- crates/language/tests/infrastructure/lifecycle.rs (4)
- crates/process/tests/bounded_command.rs (6)
- crates/process/tests/process_group_child.rs (6)
- crates/process/tests/process_table.rs (4)
- crates/providers/tests/infrastructure/path_binary_locator.rs (1)
- crates/runs/tests/infrastructure/real_modules.rs (2)
- crates/sessions/tests/infrastructure/real_session.rs (6)
- crates/sessions/tests/infrastructure/session_location.rs (2)
- crates/terminals/tests/infrastructure/output_waits.rs (2)
- crates/terminals/tests/infrastructure/real_pty.rs (4)
- crates/terminals/tests/infrastructure/shutdown.rs (3)
### T2 (processes: job objects, signals): done
Every T2 test runs on Windows. Relabelled: `process_group_child::it_leads_its_own_process_group`
("Unix only: process groups", the job tests cover Windows), `process_table::the_accounts_shell_is_a_program_that_exists`
and `relaunch::a_requested_relaunch_starts_the_new_process_marked_with_this_pid_on_exit` (T4: the
user's shell, a shell-script stand-in). The three `terminals` shutdown tests T1 had put under T4 run
on Windows (S2).

### T3 (hook transport): done
Every T3 test runs on Windows except the six in `crates/sessions/tests/infrastructure/activity_status.rs`,
relabelled T4: their fake Claude is a shell script. `forward::without_a_socket_variable_it_uses_the_runtime_dir` is Unix
only (Windows has no default pipe); `forward::without_a_socket_variable_it_sends_nothing` is its
Windows counterpart.

### T4 (programs and environment: a fake reading raw input): 1
- crates/sessions/tests/infrastructure/send_to_session.rs (1)

### T5 (Windows paths: `/…` literals, separators, `\\?\`, file sharing and locks): 679
- apps/desktop/src-tauri/tests/app/changes_commands.rs (2)
- apps/desktop/src-tauri/tests/app/folder_trust.rs (2)
- apps/desktop/src-tauri/tests/app/launcher_traces.rs (2)
### T4 (programs and environment: shell-script fakes, PATH lookup, login shell): 155
- apps/desktop/src-tauri/tests/app/deferred_environment.rs (3)
- apps/desktop/src-tauri/tests/app/folder_trust.rs (1)
- apps/desktop/src-tauri/tests/app/language_shutdown.rs (1)
- apps/desktop/src-tauri/tests/app/launcher_traces.rs (2)
- apps/desktop/src-tauri/tests/app/login_environment.rs (10)
- apps/desktop/src-tauri/tests/app/output_flow.rs (5)
- apps/desktop/src-tauri/tests/app/relaunch.rs (1)
- apps/desktop/src-tauri/tests/app/session_commands.rs (3)
- apps/desktop/src-tauri/tests/app/shutdown.rs (3)
- apps/desktop/src-tauri/tests/app/terminal_commands.rs (1)
- crates/assist/tests/infrastructure/claude_headless.rs (13)
- crates/assist/tests/infrastructure/cli_process.rs (1)
- crates/assist/tests/infrastructure/codex_exec.rs (5)
- crates/changes/tests/infrastructure/git_process.rs (3)
- crates/language/tests/infrastructure/launcher.rs (1)
- crates/language/tests/infrastructure/lifecycle.rs (7)
- crates/language/tests/infrastructure/real_server.rs (8)
- crates/language/tests/infrastructure/unread_messages.rs (5)
- crates/language/tests/infrastructure/unused_server_check.rs (3)
- crates/process/tests/bounded_command.rs (22)
- crates/process/tests/process_table.rs (1)
- crates/providers/tests/application/list_providers.rs (2)
- crates/providers/tests/infrastructure/path_binary_locator.rs (5)
- crates/pulls/tests/infrastructure/gh_code_host.rs (19)
- crates/runs/tests/infrastructure/real_modules.rs (2)
- crates/sessions/tests/infrastructure/activity_status.rs (6)
- crates/sessions/tests/infrastructure/real_session.rs (6)
- crates/sessions/tests/infrastructure/send_to_session.rs (1)
- crates/terminals/tests/infrastructure/output_waits.rs (6)
- crates/terminals/tests/infrastructure/real_pty.rs (8)
- crates/test-support/tests/process.rs (1)

### T5 (Windows paths: `/…` literals, separators, `\\?\`, file sharing and locks): 677
- apps/desktop/src-tauri/tests/app/changes_commands.rs (2)
- apps/desktop/src-tauri/tests/app/folder_trust.rs (2)
- apps/desktop/src-tauri/tests/app/language_commands.rs (2)
- apps/desktop/src-tauri/tests/app/open_work_roots.rs (1)
- apps/desktop/src-tauri/tests/app/pull_requests.rs (4)
- apps/desktop/src-tauri/tests/app/updater.rs (4)
- apps/desktop/src-tauri/tests/app/window_identity.rs (2)
- apps/desktop/src-tauri/tests/instance_lock.rs (2)
- apps/desktop/src-tauri/tests/legacy_data.rs (4)
- crates/agents/tests/infrastructure/transcript_reader.rs (1)
- crates/assist/tests/application/cancel_assist.rs (5)
- crates/assist/tests/application/errors.rs (2)
- crates/assist/tests/application/start_assist.rs (13)
- crates/assist/tests/infrastructure/claude_headless.rs (1)
- crates/assist/tests/infrastructure/module_wiring.rs (6)
- crates/assist/tests/infrastructure/project_files.rs (1)
- crates/catalog/tests/application/errors.rs (1)
- crates/catalog/tests/application/list_catalog.rs (4)
- crates/catalog/tests/application/read_catalog_item.rs (4)
- crates/catalog/tests/application/watch_catalog.rs (5)
- crates/catalog/tests/infrastructure/catalog_files.rs (4)
- crates/catalog/tests/infrastructure/linked_definitions.rs (2)
- crates/catalog/tests/infrastructure/plugins.rs (2)
- crates/catalog/tests/infrastructure/watching.rs (3)
- crates/changes/tests/application/compare_worktrees.rs (3)
- crates/changes/tests/application/known_roots.rs (2)
- crates/changes/tests/application/list_changes.rs (6)
- crates/changes/tests/application/list_pushed_changes.rs (7)
- crates/changes/tests/application/list_worktree_changes.rs (2)
- crates/changes/tests/application/read_file_at_revision.rs (5)
- crates/changes/tests/application/read_file_line_changes.rs (3)
- crates/changes/tests/application/read_worktree_file_status.rs (4)
- crates/changes/tests/application/refresh_changes.rs (2)
- crates/changes/tests/application/set_base_branch.rs (3)
- crates/changes/tests/infrastructure/changes_refresh.rs (1)
- crates/changes/tests/infrastructure/compare.rs (2)
- crates/changes/tests/infrastructure/default_branch.rs (2)
- crates/changes/tests/infrastructure/git_process.rs (1)
- crates/changes/tests/infrastructure/git_state_watcher.rs (1)
- crates/changes/tests/infrastructure/list_changes.rs (1)
- crates/changes/tests/infrastructure/overview.rs (2)
- crates/changes/tests/infrastructure/pushed_changes.rs (3)
- crates/changes/tests/infrastructure/repository_config.rs (14)
- crates/changes/tests/infrastructure/worktree_admin.rs (2)
- crates/files/src/domain/model/changed_paths.rs (5)
- crates/files/src/domain/model/file_root.rs (5)
- crates/files/src/domain/model/watched_roots.rs (3)
- crates/files/src/domain/types/entry_changes.rs (4)
- crates/files/tests/application/create_entries.rs (5)
- crates/files/tests/application/delete_entry.rs (4)
- crates/files/tests/application/duplicate_entry.rs (3)
- crates/files/tests/application/find_files.rs (4)
- crates/files/tests/application/known_roots.rs (2)
- crates/files/tests/application/list_directory.rs (6)
- crates/files/tests/application/move_entry.rs (6)
- crates/files/tests/application/path_safety.rs (4)
- crates/files/tests/application/read_file.rs (4)
- crates/files/tests/application/rename_entry.rs (6)
- crates/files/tests/application/reveal_in_system.rs (2)
- crates/files/tests/application/watch_root.rs (5)
- crates/files/tests/application/write_file.rs (6)
- crates/files/tests/infrastructure/atomic_save.rs (1)
- crates/files/tests/infrastructure/capped_read.rs (1)
- crates/files/tests/infrastructure/ignore_file_bounds.rs (7)
- crates/files/tests/infrastructure/large_tree.rs (1)
- crates/files/tests/infrastructure/real_listing.rs (2)
- crates/files/tests/infrastructure/real_operations.rs (1)
- crates/language/src/domain/model/document_path.rs (1)
- crates/language/src/domain/model/language_server.rs (9)
- crates/language/src/domain/model/language_server_limits.rs (2)
- crates/language/src/domain/model/server_root.rs (1)
- crates/language/tests/application/close_language_document.rs (4)
- crates/language/tests/application/connect_language_server.rs (3)
- crates/language/tests/application/expire_language_documents.rs (3)
- crates/language/tests/application/folder_trust.rs (6)
- crates/language/tests/application/known_roots.rs (2)
- crates/language/tests/application/language_server_preferences.rs (4)
- crates/language/tests/application/lifecycle_lock.rs (4)
- crates/language/tests/application/list_language_servers.rs (1)
- crates/language/tests/application/open_language_document.rs (9)
- crates/language/tests/application/send_to_language_server.rs (3)
- crates/language/tests/application/server_exit.rs (2)
- crates/language/tests/application/stop_all_language_servers.rs (3)
- crates/language/tests/application/stop_language_server.rs (3)
- crates/language/tests/application/stop_unused_language_servers.rs (2)
- crates/process/tests/git_restrictions.rs (3)
- crates/projects/src/domain/model/project.rs (7)
- crates/projects/src/domain/model/project_root.rs (3)
- crates/projects/src/domain/services/worktree_attribution.rs (6)
- crates/projects/tests/application/close_project.rs (2)
- crates/projects/tests/application/folder_trust.rs (6)
- crates/projects/tests/application/list_open_projects.rs (1)
- crates/projects/tests/application/list_recent_projects.rs (3)
- crates/projects/tests/application/open_project.rs (9)
- crates/projects/tests/application/project_worktrees.rs (24)
- crates/projects/tests/application/update_project_settings.rs (4)
- crates/projects/tests/infrastructure/folder_trust.rs (1)
- crates/projects/tests/infrastructure/git_worktrees.rs (5)
- crates/projects/tests/infrastructure/linked_worktree_folders.rs (8)
- crates/projects/tests/infrastructure/subfolder_project_reads.rs (4)
- crates/projects/tests/infrastructure/trusted_git_reads.rs (1)
- crates/projects/tests/presentation/event_handlers.rs (1)
- crates/providers/src/domain/model/activity_hook.rs (5)
- crates/providers/src/domain/services/launch_plan/tests.rs (21)
- crates/providers/src/domain/services/tool_call_paths.rs (5)
- crates/providers/tests/application/list_providers.rs (2)
- crates/providers/tests/application/plan_launch.rs (11)
- crates/providers/tests/infrastructure/codex_model_cache.rs (1)
- crates/providers/tests/infrastructure/codex_rollout_locator.rs (10)
- crates/providers/tests/infrastructure/path_binary_locator.rs (4)
- crates/pulls/tests/application/default_branch.rs (1)
- crates/pulls/tests/application/pull_request_for.rs (10)
- crates/pulls/tests/application/refresh_due_pull_requests.rs (1)
- crates/pulls/tests/application/refresh_pull_request.rs (2)
- crates/pulls/tests/infrastructure/gh_code_host.rs (2)
- crates/reviews/tests/application/add_review_comment.rs (4)
- crates/reviews/tests/application/edit_and_delete.rs (2)
- crates/reviews/tests/application/reanchor_review_comments.rs (3)
- crates/reviews/tests/application/send_review.rs (9)
- crates/reviews/tests/infrastructure/real_modules.rs (3)
- crates/reviews/tests/infrastructure/sqlite_review_comments.rs (2)
- crates/reviews/tests/presentation/event_handlers.rs (2)
- crates/runs/tests/application/annotations.rs (4)
- crates/runs/tests/application/configurations.rs (6)
- crates/runs/tests/application/detection.rs (6)
- crates/runs/tests/application/errors.rs (1)
- crates/runs/tests/application/previews.rs (14)
- crates/runs/tests/application/restart_race.rs (4)
- crates/runs/tests/application/run_outputs.rs (3)
- crates/runs/tests/application/runs.rs (16)
- crates/runs/tests/infrastructure/detection_bounds.rs (1)
- crates/runs/tests/presentation/event_handlers.rs (1)
- crates/runs/tests/presentation/exit_dispatch.rs (1)
- crates/sessions/tests/application/create_session_in_worktree.rs (3)
- crates/sessions/tests/application/session_sets.rs (1)
- crates/sessions/tests/infrastructure/linked_worktree_folders.rs (1)
- crates/shared/tests/paths.rs (3)
- crates/terminals/src/domain/model/terminal.rs (4)
- crates/terminals/src/domain/model/working_directory.rs (1)
- crates/terminals/tests/application/count_terminal_output.rs (3)
- crates/terminals/tests/application/errors.rs (2)
- crates/terminals/tests/application/find_terminal_directory.rs (2)
- crates/terminals/tests/application/kill_all_terminals.rs (1)
- crates/terminals/tests/application/kill_terminal.rs (2)
- crates/terminals/tests/application/resize_terminal.rs (3)
- crates/terminals/tests/application/start_terminal.rs (7)
- crates/terminals/tests/application/terminal_exit.rs (5)
- crates/terminals/tests/application/terminal_processes.rs (4)
- crates/terminals/tests/application/write_terminal.rs (2)
- crates/workflows/tests/application/create_workflow_profile.rs (4)
- crates/workflows/tests/application/errors.rs (2)
- crates/workflows/tests/application/features.rs (5)
- crates/workflows/tests/application/known_roots.rs (2)
- crates/workflows/tests/application/list_artifacts.rs (3)
- crates/workflows/tests/application/list_plans_across_worktrees.rs (4)
- crates/workflows/tests/application/listing_limits.rs (11)
- crates/workflows/tests/application/read_artifact_document.rs (3)
- crates/workflows/tests/application/read_plan_progress.rs (3)
- crates/workflows/tests/application/read_task_lists.rs (7)
- crates/workflows/tests/application/resolve_session_workflow.rs (7)
- crates/workflows/tests/application/ticket_detection.rs (12)
- crates/workflows/tests/application/watch_artifacts.rs (7)
- crates/workflows/tests/application/workflow_setup.rs (14)
- crates/workflows/tests/infrastructure/detection.rs (1)
- crates/workflows/tests/infrastructure/git_worktrees.rs (2)
- crates/workflows/tests/infrastructure/large_changelog.rs (3)
- crates/workflows/tests/infrastructure/listing_limits.rs (2)
- crates/workflows/tests/infrastructure/ordinary_repository.rs (1)
- crates/workflows/tests/infrastructure/profile_files.rs (2)
- crates/workflows/tests/infrastructure/stored_workflows.rs (1)
- crates/workflows/tests/infrastructure/ticket_detection.rs (2)
- crates/workflows/tests/infrastructure/watching.rs (1)

### T6 (WebView2 IPC origin, resource monitor): done
Every T6 test reaches the app through the IPC on Windows. 33 of the 39 app IPC tests and the 6 resources
tests run there; 12 then failed on what is not ported yet and are relabelled: T4 (the terminal's shell is
`/bin/sh`, the fake Claude a shell script, the fake language server a Python script) for
`output_flow.rs` (5), `session_commands.rs` (3), `terminal_commands.rs` (1), `folder_trust.rs` (1); T5
(the trusted folder is not recognized through `\\?\` paths, its fake server a script too) for
`language_commands.rs` (2), listed with those tasks above.

### Unix only (stay ignored: modes, owners, inodes; a held folder cannot be moved on Windows; POSIX shells typed into a PTY; `setsid`; `exec >&-`; the login shell): 69
- apps/desktop/src-tauri/tests/app/deferred_environment.rs (3)
- apps/desktop/src-tauri/tests/app/login_environment.rs (10)
### Unix only (stay ignored: modes, owners, inodes; a held folder cannot be moved on Windows): 43
- apps/desktop/src-tauri/tests/app/preview_host.rs (1)
- apps/desktop/src-tauri/tests/app/stage_tack_hook.rs (5)
- apps/desktop/src-tauri/tests/instance_lock.rs (1)
- apps/desktop/src-tauri/tests/logging.rs (2)
- crates/arch-tests/tests/fixtures.rs (1)
- crates/assist/tests/infrastructure/claude_headless.rs (1)
- crates/changes/tests/infrastructure/repository_config.rs (2)
- crates/files/tests/infrastructure/atomic_save.rs (5)
- crates/files/tests/infrastructure/real_files.rs (1)
- crates/files/tests/infrastructure/reveal.rs (3)
- crates/files/tests/infrastructure/swapped_folders.rs (3)
- crates/process/tests/bounded_command.rs (12)
- crates/runs/tests/infrastructure/preview_files.rs (1)
- crates/sessions/tests/infrastructure/sqlite_sessions.rs (1)
- crates/storage/tests/private_files.rs (5)
- crates/storage/tests/startup.rs (2)
- crates/terminals/tests/infrastructure/output_waits.rs (4)
- crates/terminals/tests/infrastructure/real_pty.rs (6)
- crates/workflows/tests/infrastructure/git_worktrees.rs (1)

## Coverage Notes
The real app on Windows (installer, SmartScreen, Claude Code hooks) is checked by hand before release.
Only a tagged release proves the rest of S8: the updater's signature over the installer (`sign`),
Authenticode signing (`windows-sign`, needs a certificate), and an installed signed release updating
itself through the next installer (`AppExit` runs it after the shutdown; not reachable from tests:
an `Update` comes only from a real check).
