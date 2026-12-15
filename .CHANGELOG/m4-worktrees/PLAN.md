# M4 — Projects and git (worktrees)

Goal: the app shows where work happens. Every project lists its worktrees; each session and each subagent
gets an active worktree from what it touches; Files, Changes and Artifacts follow it (Auto) or a pinned
worktree; the project's worktree mode can create worktrees for new sessions.

Doc refs: TECHNICAL.md §3.5 Project (Following the session, Work delegated to a worktree), §4.1, §5, §8 (M4 row).

Scope notes: base is `integration` at 79fce88 (W2 done: `locationChanged` from hook cwd, `KnownRoots` with
project worktrees). Real-run trigger: the main agent ran `git worktree add` and delegated to a subagent; the
session cwd never moved, so every panel stayed on `main`.

## Acceptance
- [x] Given a project with worktrees, When it is open, Then the sidebar lists them under the project with their branch, and a worktree added or removed outside the app appears/disappears within 2 s.
- [x] Given a subagent edits files in `.claude/worktrees/X` while the session stays at the root, Then the subagent's active worktree is X (Agents tab shows it) and the session row shows X as active.
- [x] Given Bash commands with `cd <dir>`, `git -C <dir>` or absolute paths inside a worktree, Then they count for attribution; paths outside every worktree of the project are ignored.
- [x] Given the context selector on Auto, Then Files, Changes and Artifacts show the active worktree of the session, or of the subagent selected in Agents; picking a worktree pins it until set back to Auto; clicking a sidebar worktree or a subagent's worktree switches the context. (Later: the context moves to a subagent's worktree only when it is clicked, and the selector is read-only outside the main worktree.)
- [x] Given the session itself moves (hook cwd, `EnterWorktree`), Then open editor panes are remapped to the same relative path in the new worktree; a dirty one stays on the old path with a warning.
- [x] Given a Codex session (no cwd in hooks), Then its cwd is polled from `/proc/<pid>/cwd` and follows the same rules.
- [x] Given worktree mode Create (or Ask, after confirming), When a session is created, Then the app creates `.claude/worktrees/<name>` on a new branch from `worktree_name_template` and launches the session there; Off never creates.
- [x] Gate green.

## Tasks
- [x] T1 Backend: worktrees, attribution, worktree mode — agent: rust-feature-builder
  - Scope:
    - projects: `ListProjectWorktrees` query (path, branch, head, is_main, locked/prunable) via the git port (reuse the existing worktree parser; one parser only); watcher on `<git-common-dir>/worktrees` → `ProjectWorktreesChanged` (UI event `project-worktrees-changed`); `UpdateProjectSettings` for `worktree_mode` (Off|Create|Ask) + `worktree_name_template` (migration); `CreateProjectWorktree {projectId, name}` (git worktree add -b <name>, under `.claude/worktrees/`, validated name).
    - sessions/agents: attribution as a pure domain service — tool-call paths (Read/Edit/Write/NotebookEdit `file_path`, Grep/Glob `path`, Bash `cd <dir>`, `git -C <dir>`, absolute paths) matched against the project's worktrees (longest prefix wins) → `active_worktree` per session and per subagent (most recent match). Events `SessionWorkContextChanged {sessionId, worktreePath}` and the subagent's in `agents-changed`. Expose `activeWorktree` on `SessionView` and on the agent view.
    - Codex: `/proc/<pid>/cwd` polling (2 s) feeding the same location rule as hook cwd.
    - createSession with worktree mode Create: create the worktree first, launch there; Ask: the command takes `worktree: {create: bool, name?}` from the UI.
  - Done when: unit tests for the attribution parser (Bash forms, quoting, relative paths after cd, non-worktree paths), integration tests on temp repos with worktrees (list, watcher add/remove, create), handler tests for attribution events, migration test; bindings regenerated; gate green.
- [x] T2 UI: worktrees in sidebar, context selector, remap — agent: ui-feature-builder
  - Depends on: T1
  - Scope: sidebar worktree rows under each project (branch, active marker, click = set context); context selector in Files/Changes/Artifacts headers (Auto + main + worktrees, active ones marked, pin); Agents tab shows each subagent's worktree (click = set context); status bar shows the context branch; remap open editor panes on session move (dirty → stays + warning); project settings dialog for worktree mode/template; New session dialog: worktree option when mode is Ask; i18n en+es.
  - Done when: Vitest for each scenario under StrictMode; headless screenshots; gate green.
