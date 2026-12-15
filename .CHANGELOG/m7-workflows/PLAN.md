# M7 — Workflows (SDD artifacts panel)

Goal: per root and branch, show the SDD artifacts skills produce — ticket, task progress, documents — live, driven by a declarative per-project profile.

Doc refs: TECHNICAL.md §1.1 (R14), §3.5 Workflows (SDD), §5 (Artifacts tab, plans index).

Scope notes: standalone module taking (root, branch); session-following comes in M4. Markdown rendering reuses a minimal renderer here (the full viewer lands with M5a; reconcile on merge). UI strings in `src/workflows/i18n/{en,es}.ts`.

## Acceptance
- [x] Given a project with `.aiside/workflow.toml` (`version = 1`), When the Artifacts tab opens for a branch, Then the ticket is derived from the branch by the profile's regex and shown (with its link if `url` is set).
- [x] Given a `tasks` artifact, Then the panel shows `done/total`, the current (`[>]`) task and the list; `[!]` shows as blocked.
- [x] Given `doc` artifacts (path or glob), Then each is listed and renders as Markdown.
- [x] Given an agent edits a document or ticks a task, Then the panel updates within a second.
- [x] Given the plans index (`Ctrl+Shift+L`), Then all plans across the repo and its worktrees are listed with progress.
- [x] Given an invalid or newer-version profile, Then a clear error is shown; given no profile, the tab offers to create one from the built-in SDD template. (Later, M14: with no profile the layout is detected and a preset applies; Project settings → Artifacts replaces the template offer.)
- [x] Gate green.

## Tasks
- [x] T1 Build the `workflows` module (backend) — agent: rust-feature-builder
  - Scope: `crates/workflows`: `WorkflowProfile` (TOML, versioned), `ArtifactSpec`, `TicketRef`, `TaskList` parser (pure), path variables `{ticket}`/`{branch}`/`{session_name}`; ports `WorkflowProfileSource`, file reading/watching (own minimal port; reconcile with `files` on merge); use cases from §3.5 Workflows incl. `ListPlansAcrossWorktrees`; built-in SDD template; Tauri commands + `artifacts-changed` event.
  - Done when: unit tests for parser/profile/versions; infra tests on temp repos with worktrees; gate green.
- [x] T2 Build the Artifacts panel and plans index (UI) — agent: ui-feature-builder
  - Depends on: T1
  - Done when: Vitest for ticket header, progress, task states, docs list, errors, plans index; gate green.
