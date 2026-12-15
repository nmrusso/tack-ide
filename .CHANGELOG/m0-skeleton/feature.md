# M0 — Skeleton

## Context
First runnable slice of ai-sessions-ide: proves the stack (Tauri 2 + Rust crates + React + xterm) and
the architecture gate before any product feature is built on top.

## Behavior
The app opens a window with one tab running the user's `$SHELL` in an embedded terminal. The terminal
has focus as soon as it is shown, follows window resizes, and its process dies with the app.

## Acceptance Criteria
See PLAN.md › Acceptance (same lines).

## Key Decisions
- One crate per module; layer rules enforced by `crates/arch-tests` (TECHNICAL.md §3.6).
- Terminal output streams through a Tauri `Channel<Vec<u8>>`, not domain events.
- UI types come from `tauri-specta` bindings.
- Ports have no `I` prefix (standard Rust naming).
- Handlers are sync when their work is blocking; async entry points use `spawn_blocking`.
- `write_terminal`/`resize_terminal`/`kill_terminal` are sync Tauri commands so input reaches the PTY in
  order; the UI also serializes writes per terminal.
- Killing a terminal ends its whole process session (setsid), including background jobs; the shell is
  reaped only after its session is ended (no PID-reuse window). Cleanup runs once, on `RunEvent::Exit`;
  SIGTERM/SIGINT/SIGHUP only request the exit.
- Global shortcuts never use plain `Ctrl+<key>` (those belong to the terminal): `Ctrl+Shift+<key>`,
  `Alt+<digit>`, `Ctrl+Tab`, F-keys.
- M0 shell starts in the home dir; the project dir comes with sessions (M1).

## Follow-ups
- Output channel sends JSON number arrays; switch to raw bytes for throughput.
- Links in the terminal are inert until the opener plugin is added.
- No close-tab path yet (M1).
- JS bundle 834 kB: lazy-load the WebGL addon if startup suffers.
