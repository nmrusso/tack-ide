# M1 — Sessions

Goal: open project folders and run many named Claude / Codex sessions in tabs, each in a focused
embedded terminal in its project root, switching between them instantly from the keyboard.

Doc refs: TECHNICAL.md §1.1 (R1, R2, R6–R9), §3.5 Session, Provider, Project, Terminal, §4.1, §4.3, §5.

Scope notes: state is in memory (persistence is M2). Status is lifecycle only (Starting / Running /
Exited / Failed); Working/Waiting/Idle via hooks come in M3. No git/worktree info yet (M4).

## Acceptance
Later product decision (T6): no tab bar. Read "tab" below as the session's sidebar row and its pane.

- [x] Given `claude` and/or `codex` on PATH, When the app starts, Then each provider is listed with its version; a missing one is shown as unavailable.
- [x] Given no project open, When the app starts, Then a welcome screen offers "Open folder…"; choosing a folder opens it as a project in the sidebar.
- [x] Given an open project, When I press `Ctrl+Shift+T`, choose Claude and confirm, Then a tab opens running `claude --session-id <uuid>` (plus `--name` if I typed one) in the project root, and the terminal has focus.
- [x] Given a session, When I double-click its tab or press `F2`, Then I rename it inline; the name shows in the tab and the sidebar; an empty or too long name is rejected.
- [x] Given several sessions, When I press `Alt+1…9`, `Ctrl+Tab` or `Ctrl+Shift+Tab`, or click a tab or sidebar item, Then that session shows and its terminal has focus.
- [x] Given a session, When I press `Ctrl+Shift+W` or its close button, Then its process session is killed and its tab and xterm instance are removed.
- [x] Given two open projects, When I look at the sidebar, Then sessions are grouped under their project, and `Ctrl+Shift+O` opens another folder.
- [x] Given a session whose CLI exits, Then the session shows as exited with its code and offers Restart.
- [x] Given the whole repo, When `arch-check` runs, Then every step is green.

## Tasks
- [x] T1 Build the `providers` module (backend) — agent: rust-feature-builder
  - Scope: `crates/providers`: `Provider` (kind Claude|Codex, binary path, version, available), port `BinaryLocator` (PATH lookup + `--version`, with timeout), `LaunchPlan` domain service for *new* sessions (Claude: `--session-id <uuid>` + optional `--name <name>`; Codex: plain `codex`), `ListProviders` query, `PlanLaunch` query (kind, cwd, provider session id, name → program/args/env); Tauri command `list_providers`.
  - Depends on: —
  - Parallel with: T2
  - Done when: unit tests for LaunchPlan; infra tests with fake `claude`/`codex` scripts on a temp PATH (found, missing, hanging `--version`); gate green.
- [x] T2 Build the `projects` module, minimal (backend) — agent: rust-feature-builder
  - Scope: `crates/projects`: `Project` (id, root path canonical, name from folder), `OpenProject` (rejects non-dirs; opening the same root twice returns the existing one), `CloseProject`, `ListOpenProjects`; in-memory repository behind its port; events `ProjectOpened`, `ProjectClosed`; Tauri commands. Add `tauri-plugin-dialog` to the composition root for the folder picker (UI calls it).
  - Depends on: —
  - Parallel with: T1
  - Done when: application tests with fakes; infra test on temp dirs; gate green.
- [x] T3 Build the `sessions` module (backend) — agent: rust-feature-builder
  - Scope: `crates/sessions`: `Session` aggregate + `SessionName` value object (trimmed, 1–60 chars) + status (Starting/Running/Exited(code)/Failed(msg), closed sessions immutable); use cases `CreateSession` (project root as cwd, Claude session id generated here), `RenameSession`, `CloseSession`, `ReorderSessions`, `ChangeSessionStatus`, `RestartSession`, `ListOpenSessions`; events `SessionCreated/Renamed/StatusChanged/Closed`. Starting the process: application port (e.g. `SessionTerminals`: start(session, launch, output) / stop) with an adapter that uses only the `terminals` and `providers` contracts (via their wiring/handlers), never their internals. `TerminalExited` → event handler → `ChangeSessionStatus`. Tauri commands: `create_session(command, onOutput: Channel)`, `rename_session`, `close_session`, `reorder_sessions`, `restart_session(…, onOutput)`, `list_open_sessions`, plus a `session-changed` UI event. Regenerate bindings without opening a window.
  - Depends on: T1, T2
  - Done when: application tests with fakes (create/rename/close/restart/exit flows, invariants); integration test creating a session with a fake provider binary that echoes its args, asserting cwd and args; gate green.
- [x] T4 Projects UI: welcome screen and sidebar grouping — agent: ui-feature-builder
  - Scope: `projects/` api/store/components: welcome screen (Open folder… via the dialog plugin; no recents until M2), `Ctrl+Shift+O`, sidebar project groups (collapse, close project), active project.
  - Depends on: T2
  - Done when: Vitest for welcome flow, open another, grouping; gate green.
- [x] T5 Sessions UI: tabs, new-session dialog, rename, close, switching — agent: ui-feature-builder (its tab bar was replaced by T6)
  - Scope: `sessions/` api/store/components replacing the M0 single tab: tab bar from sessions store (name, provider icon, status dot, close button), new-session dialog (`Ctrl+Shift+T`: provider from `listProviders`, unavailable disabled, optional name, project = active, changeable), inline rename (double-click / `F2`, i18n'd validation errors), close (`Ctrl+Shift+W`) disposing the xterm instance, `Alt+1…9`, `Ctrl+Tab`/`Ctrl+Shift+Tab`, sidebar items under their project; a global shortcut dispatcher fed by the registry; terminal pool keyed by session; exited state with Restart via `restartSession`.
  - Depends on: T3, T4
  - Done when: Vitest for every acceptance line on the UI side (dialog, rename validation, switching focuses, close disposes, shortcuts dispatch, restart); gate green.

## Follow-up tasks (product decision: no tab bar; sessions list in the left sidebar; split grid in the center)
- [x] T3b Expose the terminal id of a session — agent: rust-feature-builder
  - Scope: `SessionView.terminalId` (null while starting/exited) so the UI can write/resize; regenerate bindings.
- [x] T6 Workspace layout: sidebar sessions list + split panes with drag & drop — agent: ui-feature-builder
  - Scope: TECHNICAL.md §5 Layout. Replace the top tab bar: left sidebar = file tree slot (top, filled by M5a) + sessions list grouped by project (bottom, resizable); center = dockview grid; drag a session onto a pane edge to split (highlighted drop zones), middle replaces; panes resizable/closable (closing a pane never closes the session); slim pane header; split/focus/close-pane shortcuts; layout saved per project (local storage until M2 settings). Visible terminals WebGL, hidden ones DOM renderer; refit on pane resize.
  - Depends on: T3b (for real typing; can start in parallel against the contract).
