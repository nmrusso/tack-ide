# M11 — Review the diff and send it back to the agent

Goal: comment lines of a diff (Changes panel / diff panes) and send the review to the session as one
message, so the agent applies it. Works for a session's own work and for a subagent's work in another worktree.

Doc refs: TECHNICAL.md §3.5 Changes, §3.5 Project ("Subagents in the sidebar", "Context"), §5 (diff viewer), §4.1.

## Acceptance
- [x] Given a diff (uncommitted, branch, or worktree compare), When I click a line's gutter or select a range, Then I can write a comment anchored to file + side + line range; comments show inline and survive app restarts.
- [x] Given draft comments for the current context, Then a "Review (N)" bar lists them; each can be edited, deleted or jumped to.
- [x] Given "Send to session", Then one Markdown message (per comment: `path:line-range`, the quoted lines, the comment; plus an optional overall note) is written to the session's terminal as a bracketed paste and submitted; the comments are marked sent with the time.
- [x] Given the context is a subagent's worktree, Then the message goes to its parent session and says which subagent (type, description) and worktree it is about, asking to pass it to that subagent if it is still running or to apply it otherwise.
- [x] Given the session is Working, Then the send still works (the CLI queues it) and the UI says it was queued; given Exited/Failed, Send is disabled with the reason.
- [x] Given the file changed after the comment, Then the comment is re-anchored by content when possible, else marked outdated (still sendable, with its original snippet).
- [x] Gate green.

## Tasks
- [x] T1 Backend: review comments + send to session — agent: rust-feature-builder
  - Scope: new `reviews` module (crate): `ReviewComment {id, project_id, session_id, subagent_id?, worktree_path, file, side: old|new, start_line, end_line, snippet, body, state: draft|sent|outdated, created_at, sent_at?}`, SQLite table (migration), use cases Add/Update/Delete/List (by session + worktree), `ComposeReview` (pure, domain: Markdown message; subagent addressing), `SendReview` (marks sent; writes through a sessions contract command `SendToSession {session_id, text, submit}` that you add to sessions: bracketed paste `ESC[200~…ESC[201~` + `\r` through the terminals contract; refuses Exited/Failed); re-anchoring by snippet on `changes-updated`. Events `review-comments-changed`.
  - Done when: domain tests (compose, addressing, re-anchor), handler tests, migration test, terminals write test with bracketed paste, bindings regenerated, gate green.
- [x] T2 UI: inline comments in diffs, review bar, send — agent: ui-feature-builder
  - Depends on: T1 (and the W6 UI work merged into integration first).
  - Scope: gutter "+"/range selection in `DiffView` (CodeMirror merge), inline comment widgets (edit/delete/outdated), "Review (N)" bar in Changes and diff panes, Send dialog (optional overall note, preview of the message, target shown: session or "subagent X via session Y"), queued/disabled states; i18n en+es.
  - Done when: Vitest under StrictMode; headless screenshots; gate green.
