# M7 — Tests

## Test Scenarios
| Id | Layer | Given / When / Then | Test file |
| -- | ----- | ------------------- | --------- |
| S1 | domain | Task parser: each marker, nesting depth, bullets and ordered items, fenced code ignored, custom markers, `section` heading, CRLF | `crates/workflows/src/domain/model/task_list.rs` |
| S2 | domain | Task syntax: empty, padded or repeated markers rejected; longest marker wins | `crates/workflows/src/domain/model/task_syntax.rs` |
| S3 | domain | Profile: bundled SDD template parses; `version` required; newer version → unsupported (before any other check); unknown keys, bad kind, path+glob, duplicate ids, bad regex/paths → invalid | `crates/workflows/src/domain/model/workflow_profile.rs` |
| S4 | domain | Path variables resolve; missing ticket → unresolved; values can't climb out; unknown `{variable}` rejected; glob alternations kept | `crates/workflows/src/domain/model/path_template.rs`, `workflow_profile.rs` |
| S5 | domain | Ticket from branch by regex (`id` group or whole match) with link | `crates/workflows/src/domain/model/ticket_rule.rs` |
| S6 | domain | Plans index keeps one copy per plan: owner worktree > main > first | `crates/workflows/src/domain/services/plan_index.rs` |
| S7 | application | ResolveSessionWorkflow: no profile; ticket + link; branch from git; git failing → unknown; invalid/newer profile errors; relative root | `crates/workflows/tests/application/resolve_session_workflow.rs` |
| S8 | application | ListArtifacts: files, existence, progress, glob minus claimed paths, missing variable, no profile | `crates/workflows/tests/application/list_artifacts.rs` |
| S9 | application | ReadTaskList: states/depth/lines, missing file, unknown/doc artifact, own file only, glob needs one of its files | `crates/workflows/tests/application/read_task_list.rs` |
| S10 | application | ReadArtifactDocument: content, not found, path outside root | `crates/workflows/tests/application/read_artifact_document.rs` |
| S11 | application | ListPlansAcrossWorktrees: one entry per plan from its owner, progress, outside git | `crates/workflows/tests/application/list_plans_across_worktrees.rs` |
| S12 | application | Watch/Unwatch: scope = profile + artifact folders; profile only without a usable profile; reports → `ArtifactsChanged` | `crates/workflows/tests/application/watch_artifacts.rs` |
| S13 | application | CreateWorkflowProfile: SDD template; never replaces an existing (even invalid) profile | `crates/workflows/tests/application/create_workflow_profile.rs` |
| S14 | infra | Real git: branch of repo and worktree, detached, not a repo, hanging git cut by the timeout, plans across real worktrees | `crates/workflows/tests/infrastructure/git_worktrees.rs` |
| S15 | infra | Real files: create profile (no overwrite, missing root), invalid/newer file, list + read, symlink out of root refused, too large | `crates/workflows/tests/infrastructure/profile_files.rs` |
| S16 | infra | Real watcher: plan created then ticked in a worktree is published within the budget; profile edit published; unrelated files ignored; unwatch stops | `crates/workflows/tests/infrastructure/watching.rs` |
| S17 | infra | Dogfood: this repo's `.aiside/workflow.toml` loads and finds `.CHANGELOG/m7-workflows/{PLAN,feature,tests}.md`, counting only `## Tasks` | `crates/workflows/tests/infrastructure/dogfood.rs` |
| S18 | UI | Artifacts panel: ticket header (link when `url`, none for the branch), `done/total` bar with current `[>]` and blocked count, task states and depth, docs list (missing disabled) rendered as sanitized GFM Markdown, live refresh on `artifacts-changed` (own root only), invalid/newer profile errors with reason, retry, no profile → create from SDD template, watch on mount / unwatch on unmount, follows the active project, live updates off, Spanish | `apps/desktop/ui/src/workflows/components/ArtifactsPanel.test.tsx` |
| S19 | gate | `arch-check` green | — |
| S20 | UI | Plans index: `Ctrl+Shift+L` opens/toggles it (also from a focused terminal), every plan with progress, main checkout and inherited copies marked, Esc closes and returns the focus, no plans / no project / error | `apps/desktop/ui/src/workflows/components/PlansIndexDialog.test.tsx` |
| S21 | UI | `WorkflowProgressBadge`: `3/8` with an accessible label, complete and blocked marks, nothing for an empty list, Spanish | `apps/desktop/ui/src/workflows/components/WorkflowProgressBadge.test.tsx` |
| S22 | UI | Artifacts store: load + watch, no profile still watched, profile errors kept, refetch on own root only, re-watch when the profile appears, create never fails on an existing profile, one open document reloaded on refresh, late answers after close dropped, watch failure flagged | `apps/desktop/ui/src/workflows/store/artifactsStore.test.ts` |
| S23 | UI | App wiring: Artifacts tab shows the active project's workflow; `Ctrl+Shift+L` reaches the plans index while the terminal has the keyboard | `apps/desktop/ui/src/App.test.tsx` |

## Coverage Notes
Infrastructure tests run on temporary repositories with linked worktrees; git runs with an isolated
config. The dogfood test passes the branch explicitly, so git never runs on the real repository.
