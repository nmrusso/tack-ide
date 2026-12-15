# M15 — Session sets: park a project's sessions and restore them later

Goal: put away all of a project's open sessions under a name, work on something else, and later bring the
whole set back — every session resumed in its own conversation, in its worktree, with the layout as it was.

Doc refs: TECHNICAL.md §3.5 Session (restore on startup, resume), §3.5 Project, §5 Layout.

Decisions (user, 2026-12-14): sets are per project; several per project; parking stops the processes (frees
resources) but keeps each conversation resumable.

## Acceptance
- [x] Given a project with open sessions, When I choose "Save sessions as…" (project context menu / palette) and give a name, Then a set is stored with, per session: name, provider, launch options, cwd/active worktree, provider conversation id (Claude `--resume <id>`, Codex `resume <id>`), and the layout of their panes; and the sessions are closed.
- [x] Given saved sets, Then the project shows them (sidebar "Saved sets" folded group + palette), each with name, session count, saved date; rename and delete.
- [x] Given "Restore", When the project has open sessions, Then I'm asked: save them as a set first / close them / keep them open alongside; then every session of the set is relaunched resuming its conversation, in its worktree (if the worktree is gone: fall back to the project root and say so), and the panes are arranged as saved.
- [x] Given a session whose conversation can't be resumed (no id, provider error), Then it opens fresh with a notice; the rest restore normally.
- [x] Given "Save current set" while a restored set is active, Then it updates that set (ask: update / save as new).
- [x] Sets survive app restarts; a restored set is removed only if I choose "restore and forget".
- [x] Gate green.

## Tasks
- [x] T1 Backend: session sets — agent: rust-feature-builder
  - Scope: in the sessions module (or a new `sets` module if cleaner per architecture-guide): `SessionSet {id, project_id, name, created_at, updated_at, entries[{name, provider, launch_options, cwd, worktree?, conversation_id?, layout_slot}], layout_json}`; migration (pick a version after 20261216130000); commands `saveSessionSet({projectId, name, sessionIds?, layoutJson, closeSessions})`, `listSessionSets({projectId})`, `renameSessionSet`, `deleteSessionSet`, `restoreSessionSet({setId, forget})` → per entry result {sessionId | error kind}, `updateSessionSet`; reuse the existing resume/launch paths (no new process code); event `session-sets-changed`. Conversation id comes from what the sessions module already records (hooks SessionStart / transcript path).
  - Done when: domain + application tests with fakes, sqlite repo + migration test, resume-fallback test, bindings regenerated, gate green.
- [x] T2 UI: save/restore flows, sidebar group, palette, layout restore — agent: ui-feature-builder
  - Depends on: T1.
  - Done when: Vitest under StrictMode; headless screenshots; gate green.
