# Tack IDE on Windows

Goal: Tack IDE builds, passes the gate and is released for Windows (x86_64) with the same features as on
Linux, from the same tag as the Linux and macOS releases.
Doc refs: TECHNICAL.md §2 (process, environment), §3.5 (Provider, Terminals, Resources), §6 (distribution)
Depends on: macos-port T1–T2 (portable wait and process module).

## Acceptance
- [x] S1 Given the workspace on a Windows runner, When the gate runs, Then it compiles and every test passes; a test of a Unix-only adapter is skipped there by name, not silently.
- [x] S2 Given a session or a git, gh or language-server call on Windows, When it ends or is stopped, Then every process it started ends too, and no console window flashes.
- [x] S3 Given Claude Code or Codex in a session on Windows, When they report activity or ask for permission, Then the app gets it through a channel only the user's processes can use, and answers it as on Linux.
- [x] S4 Given the app on Windows, When a session starts, Then it finds the programs the user's terminal finds (claude.cmd, codex.cmd, git, gh, node), and the terminal runs the user's shell (PowerShell by default).
- [ ] S5 Given paths with drive letters, backslashes and any case, When the app compares, shows or opens them (files, changes, worktrees, language servers), Then it treats them as the same file as Windows does.
- [ ] S6 Given the installed app on Windows, When it starts, Then its window loads its own UI and nothing else; previews behave as on Linux or say what they cannot do.
- [x] S7 Given a running session on Windows, When the status bar shows its CPU and memory, Then they are the session's and its children's.
- [ ] S8 Given a v* tag, When the release runs, Then the draft has an NSIS installer and latest.json names windows-x86_64; signed when a certificate secret exists, unsigned otherwise; the app updates itself after the user confirms.

## Tasks
- [x] T1 Compile and test on Windows — agent: rust-feature-builder
  - Scope: cfg(unix) gating of nix/rustix and std::os::unix users, a Windows FolderHandle, arch-test OS_IO rules, a Windows CI job. S1
  - Depends on: macos-port T1
- [x] T2 Processes on Windows: job objects, no console windows, shutdown — agent: rust-feature-builder
  - Scope: crates/process, crates/terminals, language servers, shutdown.rs. S2
  - Depends on: T1
- [x] T3 Hook transport on Windows — agent: rust-feature-builder
  - Scope: apps/tack-hook and the providers hook listener: named pipe restricted to the user, tack-hook.exe, the hook command line Claude Code runs on Windows (checked for real). S3
  - Depends on: T1
- [x] T4 Environment and shell on Windows — agent: rust-feature-builder
  - Scope: login environment without a login shell, PATHEXT, case-insensitive Path, default shell, npm folders. S4
  - Depends on: T1
- [ ] T5 Windows paths in Rust and UI — agents: rust-feature-builder + ui-feature-builder
  - Scope: canonicalization without \\?\, separators, case, file:// URIs for C:. S5
  - Depends on: T1
- [x] T6 Webview origin, guards and previews on WebView2; resources adapter — agent: rust-feature-builder
  - Scope: navigation_guards (http://tauri.localhost), response guard, preview_host, crates/resources, reveal in Explorer. S6, S7
  - S6 stays open: Windows tests prove the guard, the IPC origin, reveal and the Recycle Bin; the installed app's start is checked by hand (T7).
  - Depends on: T1
- [>] T7 Package and release for Windows — agent: rust-feature-builder
  - Scope: NSIS bundle, .ico, tack-hook sidecar, updater, release.yml Windows job, latest.json, optional Authenticode signing, docs/RELEASING.md. S8
  - Built and checked by `windows-preview.yml` (silent install, files, uninstall); finished after a real tagged release proves the updater's signature, the self-update and, with a certificate, Authenticode.
  - Depends on: T2–T6
