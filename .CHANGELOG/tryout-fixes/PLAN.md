# Fixes from trying the app

Goal: what a subagent needs is visible and answerable without looking for it, a session starts without
typing anything, and the app has its own logo.
Doc refs: TECHNICAL.md §3.5 (Agents, Inbox, Session, Provider), §5 (UI), §6

## Acceptance
- [ ] S1 Given a subagent with a pending request, When the sidebar shows it, Then its dot and text say it waits for the user, and that wins over stalled and silent.
- [ ] S2 Given a subagent waiting for the user, When time passes, Then it is never reported as stalled or silent; once answered it counts again from the answer.
- [ ] S3 Given a session whose main agent is idle, When one of its subagents works or waits for the user, Then the session's row and the status bar say so.
- [ ] S4 Given a subagent's pending request, When its session is on screen, Then a bar over the terminal names it and offers Review, Allow and Deny with the Inbox's rules.
- [ ] S5 Given a subagent's new pending request and the app in the background or another session on screen, Then a system notification says so once.
- [ ] S6 Given a subagent that ended, When it works again, Then it is listed as running with its activity, also if the user had cleared it.
- [ ] S7 Given the new session dialog, When it opens or the provider or project changes, Then the name field holds the default name, selected; a name the user typed is never replaced.
- [ ] S8 Given the new session dialog, When the user opens the model list, Then it offers Default, the provider's models and Other… (free text), for Claude and Codex; the assistant's settings use the same control.
- [ ] S9 Given the app started from the desktop menu, When the user's login shell is slow or waits for a terminal, Then the app still finds the CLIs, without a long wait.
- [ ] S10 Given the installed app or its development run, When it is open, Then the dock shows the app's logo (the sail).
- [ ] S11 Given sessions and subagents of a project with pull requests, When the PRs tab opens, Then it lists them all, the ones that need the user first, and a click goes to the session or subagent that works on it.
- [ ] S12 Given a subagent that finished, When its pull request is still open, Then it stays listed and up to date until it is merged or closed.
- [ ] S13 Given a pull request anywhere in the app, When the user presses its copy button, Then its URL is in the clipboard and the app says so.
- [ ] S14 Given a narrow sidebar, When a row has a pull request, Then its number is readable with its CI state.
- [ ] S15 Given a worktree with changes and a pull request, When the Changes tab opens, Then the changed files are at the top, with one line at most about the pull request and the commits not pushed.
- [ ] S16 Given a pull request, When its detail opens in the PRs tab, Then it shows what needs the user, the files as pushed (not the local ones) and, last, the checks, closed when none fails.
- [ ] S17 Given an open session, When the user saves it for later, Then only that session closes and it is listed under its project as saved for later; the others are untouched.
- [ ] S18 Given a session saved for later, When the user opens it, Then it alone comes back, in its conversation and folder, beside the open ones, without questions, and leaves the list.
- [x] S19 Given the app started by `pnpm dev`, When a session starts, Then it finds the programs the user's terminal finds (`node` from nvm) and gets no variable of pnpm's, tauri's or cargo's run.

## Tasks
- [x] T1 Subagent state: waiting for the user, and running again — agent: rust-feature-builder
  - Scope: crates/agents (and its wiring), bindings. S1, S2, S6; how Claude orders the hook and its prompt for a background subagent, checked for real; notification of S5
  - Depends on: —
- [x] T2 Subagent state and requests in the sidebar, the status bar and over the terminal — agent: ui-feature-builder
  - Scope: ui features agents, inbox, workbench, session-status. S1, S3, S4, S5
  - Depends on: T1
- [x] T3 New session: default name and model list — agents: rust + ui
  - Scope: crates/sessions, crates/providers, ui features sessions and settings. S7, S8
  - Depends on: —
- [x] T4 Login shell environment — agent: rust-feature-builder
  - Scope: apps/desktop/src-tauri/src/login_environment.rs. S9
  - Depends on: —
- [x] T5 Logo and desktop entry — Scope: src-tauri/icons, tauri.conf.json, desktop entry, in-app mark. S10
  - Depends on: —
- [x] T7 Pull requests of the whole project in one tab — agents: rust + ui
  - Scope: crates/pulls, ui feature pulls, the right panel's tabs. S11–S16 (the sidebar row's layout: T2)
  - Depends on: —
- [x] T8 Save one session for later — agents: ui, and rust if a rule is missing
  - Scope: session sets (backend exists), sidebar, pane header, palette. S17, S18
  - Depends on: —
- [x] T6 Review of the whole diff, full gate
