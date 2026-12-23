# Documents tab

Goal: what a session made or named for the user (images, Markdown, CSV, PDF…) is one click away, wherever it is on disk.
Doc refs: TECHNICAL.md §3.5 (Files, Provider, Agents, Session), §5 (Right panel as a dock, panes), §6

## Acceptance
- [x] D1 Given a Claude session, When its agent or a subagent writes a document, Then it is listed in that session's documents, newest first, also when it is outside the project.
- [x] D2 Given a Claude or Codex session, When its answer names an existing document (absolute, `~`, or relative to where it works; in backticks, a link or plain text), Then it is listed; a path that does not exist or is not a document is not.
- [x] D3 Given a Codex session, When a document changes in its folder while it works, Then it is listed, as today.
- [x] D4 Given listed documents, When the app restarts and the session is restored, Then they are still listed; a file that is gone says so and cannot be opened.
- [x] D5 Given the right panel, When the user opens Documents, Then it shows the active session's documents with a thumbnail for images, name, folder and when; with none, it says what will appear there.
- [x] D6 Given a new document while the tab is not in front, When it arrives, Then the tab shows how many are new, until it is opened.
- [x] D7 Given a document, When the user clicks it, Then it opens beside the terminal: one inside the project in the normal viewer, one outside in a read-only one (image, rendered Markdown, CSV table, text).
- [x] D8 Given an image open from the list, When the user presses `←` or `→`, or its buttons, Then the previous or next image of the session shows in the same pane.
- [x] D9 Given a document the app cannot show (PDF, office, HTML, zip), When the user clicks it, Then it opens with the system's program; every document also offers Open with the system, Show in folder and Copy path.
- [x] D10 Given a path in a session's terminal, When the user clicks it, Then it opens even if it is outside the project (read-only) or cut over several lines, by the terminal or by the CLI itself.
- [x] D11 Given a file outside the project that is not among the session's documents, When the UI asks to read, open or show it, Then the backend refuses it; nothing outside the project can be written, and only known kinds of document open with the system's program. A clicked path joins them on the UI's word: the backend keeps no terminal output to check it against.

## Tasks
- [x] T1 Documents of a session — agent: rust-feature-builder
  - Scope: new crate `crates/documents` (domain, application, infrastructure, presentation), its migration, wiring, bindings. D1–D4, D11 and the backend of D7, D9, D10
  - Depends on: —
  - Done when: tests for its lines; TECHNICAL.md has the module; gate green
- [x] T2 Paths cut over several lines in the terminal — agent: ui-feature-builder
  - Scope: ui feature terminals (`xtermFactory`'s link provider). The multi-line half of D10
  - Depends on: — (parallel with T1; same agent as T9 of `feedback-fixes`)
  - Done when: tests with rows wrapped by the terminal and by the CLI (indent included); gate green
- [x] T3 Documents tab and viewer — agent: ui-feature-builder
  - Scope: new ui feature `documents`, the right panel's dock, panes, `SessionPane` (clicks on paths); the recent files list of Artifacts and `useSessionFiles` go away. D5–D10
  - Depends on: T1, T2
  - Done when: tests for its lines; TECHNICAL.md §5; gate green; checked in the real app in both themes
- [x] T4 Review of the diff, full gate — agent: arch-reviewer
  - Depends on: T1–T3
