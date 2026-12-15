# M7 — Workflows (SDD artifacts panel)

## Context
Teams that follow spec-driven development have skills that write artifacts into the repo
(`.CHANGELOG/<ticket>/{PLAN.md,feature.md,tests.md}`, tasks marked `[ ]` / `[>]` / `[x]` / `[!]`).
Following them in an IDE takes many clicks. M7 shows them next to the session producing them, live,
driven by a declarative per-project profile so the app never has to know the skills.

## Behavior
- A project describes its workflow in `.aiside/workflow.toml` (`version = 1`): how the ticket is
  derived from the branch (regex, optional link), and its artifacts — each a `path` or a `glob` with
  `{ticket}`, `{branch}`, `{session_name}`, read as a `doc` or as `tasks` (configurable checkbox
  markers, optionally only under one heading).
- For a working tree and branch (git is asked when no branch is given), the Artifacts tab shows the
  ticket, `done/total` with the current (`[>]`) task and the blocked ones, the task list, and every
  document rendered as Markdown. A glob artifact lists the files the `path` artifacts don't claim.
- It updates live: watching the profile's folder and the artifacts' folders, a change is published
  as `ArtifactsChanged` in well under a second and the UI refetches.
- The plans index (`Ctrl+Shift+L`) lists every plan of the repository and its worktrees once, from
  the worktree whose branch owns it (else the main checkout), with its progress.
- An invalid profile or one from a newer version gives a clear error; without a profile the tab
  offers to create one from the bundled SDD template. The app never rewrites an existing profile.

## Acceptance Criteria
See PLAN.md › Acceptance (same lines).

## Key Decisions
- The profile is parsed and validated in the domain (TOML text → `WorkflowProfile`); the version is
  checked before anything else, and unknown keys are errors. `version` is required.
- The profile format adds two optional keys to the documented example: `blocked` (default `[!]`) and
  `section` in an artifact's `tasks` table, so a plan's acceptance checkboxes don't count as tasks.
- The task parser is pure domain code: checkbox list items at any depth (`-`, `*`, `+`, `1.`, `1)`),
  fenced code blocks ignored, markers matched longest first.
- File reading and watching use the module's own minimal ports (`ArtifactFiles`, `ArtifactWatcher`)
  until the Files module exists; git via its CLI with a timeout and `GIT_OPTIONAL_LOCKS=0`, degrading
  to "branch unknown" when git cannot tell.
- Standalone use cases take `(root, branch, session name)`; following the session's location is M4.
- This repository dogfoods it: `.aiside/workflow.toml` keys `.CHANGELOG/{branch}/` and counts only
  the `## Tasks` list of `PLAN.md`.
