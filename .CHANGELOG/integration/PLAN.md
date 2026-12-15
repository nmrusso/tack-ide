# Integration — wire the merged modules together

Goal: the merged app behaves as one product: every panel follows the active session, the sidebar shows live status, restored sessions come back with their terminal, and the editor has language intelligence.

## Acceptance
- [x] Sidebar session rows show status (working / waiting+reason / idle / exited / interrupted), active-subagent counter and SDD progress (`3/8`); statuses are seeded at startup.
- [x] Changes, Artifacts, Files and the status bar follow the active session's cwd; switching sessions switches them instantly.
- [x] Notification click / `Ctrl+Shift+J` activates the session in a pane and focuses it; the backend knows the active session.
- [x] Restored sessions open in panes with their output and accept input.
- [x] Editor, Markdown and diffs open as panes of the grid; the editor has LSP (definition, references, hover, diagnostics, completion); go-to-definition opens other files.
- [x] One Markdown renderer and one diff view across modules.
- [x] Codex provider session id bound from the notify `thread-id`; `/clear` id change persisted and announced; language servers get the full login environment; all watchers stop on shutdown.
- [x] Gate green.

## Tasks
- [x] W1 UI wiring — agent: ui-feature-builder
- [x] W2 Backend wiring — agent: rust-feature-builder
- [x] W3 Deduplicate infrastructure across modules — agent: rust-feature-builder
  - Scope (arch review #6): one git port (changes' `GitCli` behind a contract, clears GIT_DIR/GIT_WORK_TREE, kills the process group), workflows uses the Files ports for reading/watching, one worktree-list parser, one OS notifier + one "notification texts" command, one blocking helper.
  - Depends on: W1, W2

## Review findings routed (arch review of 6fc5bb5)
- To W2: single instance + DB lock; LSP env; end agent runs on exit; close project suspends sessions; reload/shutdown releases watchers/channels; hook timestamps ordering; event-bus lag resync; stable default names with `--name`; async lock/write commands; failure kinds; roots allow-list; opener plugin.
- To W1: dispatcher skips handled/editable events; one `openExternal`; drop UI name fallback; translate failure kinds.
