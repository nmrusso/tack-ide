# Tack IDE on macOS

Goal: Tack IDE builds, passes the gate and is released for macOS (Apple Silicon and Intel) with the same
features as on Linux, from the same tag as the Linux release.
Doc refs: TECHNICAL.md §2 (process, environment), §3.5 (Provider, Terminals, Resources), §6 (distribution)

## Acceptance
- [x] S1 Given the workspace on a macOS runner, When the gate runs, Then it compiles and every test passes; a test of a Linux-only adapter is skipped there by name, not silently.
- [x] S2 Given a session or a git, gh or language-server call on macOS, When it ends or is stopped, Then every process it started ends too, and none is left behind.
- [x] S3 Given the app opened from Finder or the Dock, When a session starts, Then it finds the programs the user's zsh finds (Homebrew in /opt/homebrew and /usr/local, nvm, ~/.local/bin).
- [x] S4 Given a running session on macOS, When the status bar shows its CPU and memory, Then they are the session's and its children's, as on Linux.
- [x] S5 Given the hook on macOS, When Claude Code or Codex reports activity or asks for permission, Then the app gets it only from the user's own processes, as on Linux.
- [ ] S6 Given the app on macOS, When the user copies, pastes, undoes or quits with Cmd, Then it works in the terminals, editors and inputs; the app's shortcuts show and use Cmd.
  - Proved by tests (both platforms): the app's shortcuts use and show ⌘ on macOS, Ctrl on Linux; ⌘C copies
    a terminal's selection and Ctrl+C still reaches it; the menu bar has the app menu (Quit ⌘Q), Edit and
    Window, and none on Linux. Left for a person on a Mac: ⌘C/⌘V/⌘Z/⌘⇧Z/⌘A through the Edit menu in inputs,
    editors and terminals, and ⌘Q ending the app cleanly.
- [ ] S7 Given a file in the Files tab, When the user reveals it or moves it to the trash, Then Finder shows it, or it is in the macOS trash.
  - Proved by tests: on macOS a file, a folder and a link go to the runner's real trash (`NSFileManager`,
    no AppleScript), a swapped folder is never followed; Reveal runs `open -R <path>` (both platforms, with a
    fake `open`). Left for a person on a Mac: Finder selects the revealed entry; Delete asks for no
    permission and the entry is in the Trash.
- [ ] S8 Given a v* tag, When the release runs, Then the draft has a universal .dmg and the updater's .app.tar.gz, and latest.json names darwin-aarch64 and darwin-x86_64; signed and notarized when the Apple secrets exist, unsigned otherwise.
- [ ] S9 Given an installed macOS app, When a newer signed release is out, Then the app offers it and installs it after the user confirms.

## Tasks
- [x] T1 Compile and test on macOS — agent: rust-feature-builder
  - Scope: crates/process (waitid → portable wait), crates/providers (peer check with LocalPeerCred), crates/files (FolderHandle without O_PATH and /proc/self/fd), crates/test-support; a macOS job in a CI workflow that runs the gate. S1
  - Depends on: —
  - Done when: the gate is green on macos-14 and on Linux (macos-15: GitHub no longer offers macos-14)
- [x] T2 Processes on macOS: session end, setsid, relaunch — agent: rust-feature-builder
  - Scope: crates/process, crates/terminals (process_session without /proc), apps/desktop/src-tauri relaunch.rs. S2
  - Depends on: T1
- [x] T3 Environment of a Finder-launched app — agent: rust-feature-builder
  - Scope: login_environment.rs, login_shell_environment.rs, crates/process usual_bin_folders; /private/tmp in path comparisons. S3
  - Depends on: T1
- [x] T4 Resource monitor for macOS — agent: rust-feature-builder
  - Scope: crates/resources (an adapter beside the /proc one, chosen at wiring). S4
  - Depends on: T1
- [x] T5 Hook peer check and app modules on macOS — agent: rust-feature-builder
  - Scope: hook_socket_listener (peer uid), files revealer (open -R), trash, preview webview limits on WKWebView, response guard parity. S5, S7
  - Depends on: T1
- [x] T6 macOS menu and Cmd shortcuts — agents: rust-feature-builder + ui-feature-builder
  - Scope: the app menu (Edit menu so Cmd+C/V/Z work in the webview), UI shortcut labels and bindings (Cmd vs Ctrl), terminal copy/paste. S6
  - Depends on: T1
- [>] T7 Package and release for macOS — agent: rust-feature-builder
  - Scope: tauri.conf.json (tack-hook as externalBin, .icns), stage-tack-hook script for universal builds, updater for .app.tar.gz, release.yml macOS job, latest.json darwin entries, optional signing and notarization, docs/RELEASING.md. S8, S9
  - Depends on: T2, T3, T4, T5, T6 (packaging done ahead of them, so a tester can install a build)
  - Status: built and checked in CI (`macos-preview.yml`, the unsigned `.dmg` as an artifact); finished only
    after a real tagged release proves S8 and S9
- [x] T8 Watchers on macOS — agent: rust-feature-builder
  - Scope: crates/files (`FolderWatcher`: one recursive FSEvents watch per tree, filtered to the watched
    folders; a change from before a watch dropped), crates/process (`raise_open_files_limit`), the app's
    start; the macOS-ignored watcher tests run there. S1
  - Depends on: T1
