# M14 — Artifacts setup without touching the repo

Goal: SDD artifacts work out of the box. The app detects the convention a repo uses (Spec Kit, Kiro, the
`.CHANGELOG/<TICKET>` SDD layout), and the profile is configured from the project settings and stored in the
app by default; a repo file `.aiside/workflow.toml` stays as an advanced option and wins when present.

Doc refs: TECHNICAL.md §3.5 Workflows (SDD) — update "Where the profile lives".

Decisions (user, 2026-12-14): `.aiside/workflow.toml` is our own format, not a standard; ship presets and
auto-detect; store in the app by default so work repos get no new files.

## Acceptance
- [x] Given a project without any profile, When it opens, Then the app detects the layout: `specs/<feature>/{spec,plan,tasks}.md` → Spec Kit preset; `.kiro/specs/<feature>/{requirements,design,tasks}.md` → Kiro preset; `.CHANGELOG/<id>/PLAN.md` → SDD preset (ticket from branch `^[A-Z]+-\d+`), and Artifacts works without any action (a small "Detected: <preset> · Change" note).
- [x] Given Project settings → Artifacts, Then I can pick a preset or Custom, edit the fields in a form (artifact list: label, path pattern with `{ticket}`/`{branch}`/`{feature}`, kind doc|tasks, task markers; ticket regex + optional URL; how a feature/ticket is derived: from branch or the most recently changed folder), preview against the current branch, and save; Off disables it.
- [x] Given the profile is saved, Then it is stored in the app (per project), not in the repo; "Export to repo" writes `.aiside/workflow.toml` only when asked.
- [x] Given a repo `.aiside/workflow.toml`, Then it wins and the settings page shows it read-only with "Edit file".
- [x] Given Spec Kit / Kiro where the folder is a feature name (not a ticket), Then the feature is resolved from the branch name when it matches a folder, else the most recently modified feature folder, with a picker in the Artifacts header.
- [x] Gate green.

## Tasks
- [x] T1 Backend: presets, detection, app-stored profiles — agent: rust-feature-builder
  - Scope: workflows module: presets as data (SDD, Spec Kit, Kiro) with their task markers (Spec Kit/Kiro use `- [ ]`/`- [x]`; verify their tasks.md format from their public templates you know; tolerant parsing); `DetectWorkflow` (pure rules over a directory listing via the Files contract); profile resolution order: repo file > app-stored per project > detected preset > none; storage of per-project profiles (projects or settings contract — keep it in the workflows module's own table via migration if cleaner); `{feature}` variable + feature resolution (branch match, else most recent folder) + `listFeatures`; commands `getWorkflowSetup({projectId})` → {source: repo|app|detected|none, preset?, profile, detected?}, `saveWorkflowProfile`, `setWorkflowOff`, `exportWorkflowToRepo`, `previewWorkflow({projectId, profile, root})`. Events reuse `artifacts-changed`.
  - Done when: detection tests on fixture trees, resolution-order tests, preset parsing tests, migration test, bindings regenerated, gate green.
- [x] T2 UI: Artifacts settings page + detected note + feature picker — agent: ui-feature-builder
  - Depends on: T1.
  - Done when: Vitest under StrictMode; headless screenshots; gate green.
