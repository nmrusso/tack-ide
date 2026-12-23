# Feedback from the first outside user

## Context
Someone outside the project tried the app on a Mac with a large monitor. Everything but the terminal was too small,
with no way to change it. After closing and opening the app, a session they had never written to failed with
"No conversation found with session ID". Two requests came with it: see only the changed files in the tree, and hide
the side panels completely.

While looking into it, the installed AppImage turned out to leak its environment into the sessions: `python3` does not
start (`PYTHONHOME`) and `git fetch` fails on a library (`LD_LIBRARY_PATH`).

## Behavior
See the acceptance lines in `PLAN.md`.

## Acceptance Criteria
S1–S24 of `PLAN.md`.

## Key Decisions
- **Interface size is the webview's own zoom**, not a root font size: much of the UI is sized in pixels. Terminals scale
  too; their font size stays a separate setting on top.
- **The size is automatic until chosen.** The system's own scaling already applies; Automatic only makes up for a large
  monitor the system leaves unscaled. It goes by height, so an ultra-wide monitor does not count as a bigger one.
- **New session asks only what is needed to start.** The name is rarely known at that point, so it is given by
  renaming. This replaces S7 of `tryout-fixes` (the name field with the default name selected).
- **Dark stays the default theme**, so nobody's app changes on update. System is a choice, not the default.
- **"Only changes" means not committed**, the same set the tree colors. What is already committed on the branch stays in
  the Changes tab. Deleted files are left out: there is no file to open.
- **A hidden panel leaves no rail.** The edge of the window, the shortcut and the status bar button bring it back.
- **The empty session is not a Mac problem.** Claude Code writes a conversation's file with its first message. Checked
  with claude 2.1.356 on Linux, 2026-12-22: started with `--session-id` and closed with no message, it leaves no file;
  `--resume` of that id exits with the error; `--session-id` with the same id starts normally.
- **A conversation the app has seen is always resumed** (`sessions.conversation_seen`, set when a turn starts, reset when
  the CLI's session id changes). Only without that mark does the disk decide, which also covers sessions saved by older
  versions. The disk alone was not enough: with Claude's folder set by a wrapper script, the app looks in the wrong one.
- `window_theme.rs` joins the composition root's list of adapter files (`composition-root-only-wires`): it keeps the last
  theme for the window's first color. The review found it to be that list's intended use.
