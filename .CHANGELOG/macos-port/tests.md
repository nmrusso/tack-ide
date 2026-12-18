# Tests: Tack IDE on macOS

## Test Scenarios
- S1 CI (`.github/workflows/ci.yml`) — the gate on macos-15 and ubuntu-22.04 (macos-14 runners are no longer offered). A test of something Linux-only is ignored elsewhere by name, `#[cfg_attr(not(target_os = "linux"), ignore = "<why>")]`, so `cargo test` lists it as ignored; a Linux-only helper (`test_support::inotify_watches_*`) panics elsewhere instead of passing. Portable helpers: `test_support::{process_is_gone, process_exists}` (`/proc` on Linux, `ps` elsewhere).
  - Ignored off Linux — inotify watch counts: files `entry_watcher.rs`, `watch_limits.rs`, `watcher.rs`; projects `worktree_watcher.rs`; changes `changes_refresh.rs`; catalog `watching.rs`; workflows `watching.rs`.
  - Ignored off Linux — FSEvents reports changes from around a watch's start: catalog `watching.rs` (2), files `watcher.rs` (`watching_entries_follows_only_them_ignored_or_not`).
  - Ignored off Linux — `/proc` (live stats, thread states): resources `proc_fs_process_stats.rs`, `sampling_job.rs`; pulls `refresh_due_pull_requests.rs`, `pull_request_polling.rs`; runs `detection.rs` (T4).
  - Ignored off Linux — the freedesktop trash: files `trash.rs` (T5); GTK app id: app `window_identity.rs` (`#[cfg]`, GTK is a Linux dependency).
  - Ignored off Linux — threads counted in `/proc`: storage `block_on_storage_threads.rs`, app `jobs_shutdown.rs`, `watchers_shutdown.rs`; a Unix socket's read shutdown failing the peer's writes: providers `hook_decisions.rs` (1); watching then unwatching thousands of folders crashes the test process on macOS (FSEvents): workflows `large_changelog.rs` (1).
  - Ported: process `process_group_child.rs` (pgid via `getpgid`), providers `codex_rollout_locator.rs` (BSD `date`), `hook_listener.rs`, `hook_decisions.rs` (a socket option refused after the peer closed), files `ignore_file_bounds.rs`, runs `detection_bounds.rs`, workflows `profile_files.rs` (no `ulimit -v` on macOS: unbounded there), projects `worktree_watcher.rs` (a burst counted once the watch settled: FSEvents may report a write from right before it), terminals `support.rs`, tack-hook `forward.rs`, `decisions.rs`.
- S2 infrastructure (crates/process, crates/terminals) — a session with a background job and a grandchild: after stop, no process of it is alive (macOS and Linux).
  - Run on macOS and Linux: process `process_table.rs` (a session's members found by `getsid`, a zombie not running, a process's folder), `bounded_command.rs` (a session of its own through `perl` on macOS: leader, no terminal, 127 for a missing program); terminals `shutdown.rs` (kill all, and a shell that exits by itself, leave no background job), `output_waits.rs` (a shell that exits or is killed while its output waits), `real_pty.rs` (the given environment, the folder its process works in, its session); app `shutdown.rs`, `output_flow.rs` (floods whole and in order; a doubled `\r` of a macOS PTY tolerated), `relaunch.rs` (the previous instance waited for).
- S3 infrastructure (login_environment) — with a bare PATH and a fake zsh, the resolved PATH has the user's folders; fallback has /opt/homebrew/bin and /usr/local/bin.
  - Run on macOS and Linux: process `bounded_command.rs` (`usual_bin_folders`: Homebrew's folders on macOS after the user's, none outside the home on Linux), `process_table.rs` (the account's shell); app `login_environment.rs` (a shell that wants the terminal does not stop, now on macOS too); shared `path_alias.rs` (unit: a path reported under the real folder is spelled from the given one).
- S4 infrastructure (crates/resources) — the macOS adapter reports a child's CPU and memory for a busy test process.
- S5 infrastructure (providers hook socket) — a frame from the same uid is accepted; the peer check uses LocalPeerCred on macOS.
- S6 UI (shortcuts) + app — shortcut labels render ⌘ on macOS; the Edit menu exists on macOS.
- S7 infrastructure (files) — reveal runs `open -R <path>`; trash moves a scratch file to the trash (macOS only).
- S8 CI (release.yml) — the macOS job checks the .app holds tack-hook and latest.json has the darwin entries.
- S9 app (updater) — the updater picks the .app.tar.gz for darwin and refuses one whose signature is not the app's key.

## Coverage Notes
The real app on a Mac (dock, Finder launch, notarization prompts) is checked by hand before release.
