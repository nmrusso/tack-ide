# Tack IDE on Windows

## Context
Windows lacks what the app is built on: Unix sockets for the hook, a login shell to read the user's
environment, process groups and signals, /proc, openat. Paths have drive letters, backslashes and are
case-insensitive. WebView2 serves the app from http://tauri.localhost, which the app's navigation guard
refuses today.

## Behavior
Same app, same features. Sessions run in ConPTY with the user's shell (PowerShell by default). The hook
talks to the app over a named pipe only the user's processes can open. Processes of a session live in a
job object, so stopping a session ends all of them. Released as an NSIS installer with in-app updates.

## Acceptance Criteria
Same lines as PLAN.md (S1–S8).

## Key Decisions
- After macOS: reuses its portable process module.
- `unsafe_code = "forbid"` stays: job objects and pipe security go through maintained crates; a scoped
  exception only if none exists, decided in T2/T3.
- Whether Claude Code on Windows runs hook commands through Git Bash or cmd is checked for real in T3
  before the command line is chosen.
- No Windows machine at hand: the gate runs on GitHub's Windows runners; the app is tried by hand on
  Windows before the first Windows release is published.
- Code signing (Authenticode) costs money; without it SmartScreen warns on first run.
