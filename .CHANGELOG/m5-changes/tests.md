# M5b — Tests

## Test Scenarios
| Id | Layer | Given / When / Then | Test file |
| -- | ----- | ------------------- | --------- |
| S1 | domain | `RepoPath`, `BaseBranch`, `Revision` reject absolute/`..` paths, option-like names and `rev:path` | `crates/changes/src/domain/model/{repo_path,base_branch,revision}.rs` |
| S2 | domain | A file touched in two or more worktrees is at risk; twice in one worktree is not | `crates/changes/src/domain/model/repository_overview.rs` |
| S3 | application | ListChanges: uncommitted + on-branch groups with status and counts; base missing → empty branch group; base found on `origin`; unborn and detached HEAD; non-git and relative dir rejected | `crates/changes/tests/application/list_changes.rs` |
| S4 | application | SetBaseBranch: applies to every worktree of the repo and publishes `ChangesUpdated`; unknown or invalid branch refused | `crates/changes/tests/application/set_base_branch.rs` |
| S5 | application | ReadFileAtRevision: at a revision, on disk, missing, binary; unknown revision; escaping path and option-like revision rejected | `crates/changes/tests/application/read_file_at_revision.rs` |
| S6 | application | ListWorktreeChanges: grouped by worktree, at-risk files, unavailable worktree without changes | `crates/changes/tests/application/list_worktree_changes.rs` |
| S7 | application | CompareWorktrees: committed via heads, uncommitted via disk (equal files left out, one-sided → A/D); other repo refused | `crates/changes/tests/application/compare_worktrees.rs` |
| S8 | application | RefreshChanges publishes `ChangesUpdated`; non-git publishes nothing | `crates/changes/tests/application/refresh_changes.rs` |
| S9 | infra | Temp repo: add/modify/delete/rename/untracked with counts, ignored excluded, binary without counts; branch vs merge-base (main moving on excluded); `origin/main` fallback; chosen base; unborn; detached; non-git vs missing folder | `crates/changes/tests/infrastructure/list_changes.rs` |
| S10 | infra | Temp repo: file sides at revision / on disk, missing, folder, binary, unknown revision, symlink out of the worktree refused | `crates/changes/tests/infrastructure/files.rs` |
| S11 | infra | Temp repo with worktrees: overview grouped, at-risk across worktrees, deleted worktree folder unavailable | `crates/changes/tests/infrastructure/overview.rs` |
| S12 | infra | Temp repo with worktrees: compare committed and on disk; other repo refused | `crates/changes/tests/infrastructure/compare.rs` |
| S13 | infra | Every git call has `GIT_OPTIONAL_LOCKS=0`; a hung git is killed at the timeout; missing git → unavailable | `crates/changes/tests/infrastructure/git_process.rs` |
| S14 | UI | Changes tab groups uncommitted / on the branch with status and `+n −m` (binary without counts, rename with its old path); follows the active project; base-branch field sets the base and shows why it was refused; refresh announces and `changes-updated` reloads; error kinds shown with retry | `apps/desktop/ui/src/changes/components/ChangesPanel.test.tsx`, `apps/desktop/ui/src/changes/store/changesStore.test.ts`, `apps/desktop/ui/src/App.test.tsx` |
| S15 | UI | Selecting a file opens the diff as a split next to the terminal (terminal stays mounted) and focuses it; each side read from the right revision per group; side-by-side/unified toggle; `F7`/`Shift+F7` move between hunks only inside the diff (never from the terminal); `Esc`/close give the keyboard back to the terminal; binary / too large not shown; reload on `changes-updated` keeps the view; real CodeMirror merge view renders and navigates hunks in both layouts | `apps/desktop/ui/src/changes/components/DiffPane.test.tsx`, `apps/desktop/ui/src/changes/components/diffEditorFactory.test.ts`, `apps/desktop/ui/src/changes/store/changesStore.test.ts`, `apps/desktop/ui/src/App.test.tsx`, `apps/desktop/ui/src/shared/shortcuts/shortcuts.test.ts` |
| S16 | UI | Overview groups by worktree (unavailable ones say so) and flags at-risk files; compare two worktrees (same one refused, single worktree explained), committed / on disk lists open their diffs | `apps/desktop/ui/src/changes/components/ChangesPanel.test.tsx`, `apps/desktop/ui/src/changes/store/changesStore.test.ts` |
| S17 | UI | Non-git folder shows the "nothing to compare" message (not an error) | `apps/desktop/ui/src/changes/components/ChangesPanel.test.tsx` |
| S18 | gate | `arch-check` green | — |

## Coverage Notes
Infra tests create temp repositories (local `user.name`/`user.email`, global config isolated for the
test's own setup commands) and never touch real repositories. Fake `git` scripts stand in for a hung
git and for recording the environment git runs with.
UI tests mock `src/changes/api/changesApi` (never Tauri) and swap the CodeMirror diff for
`diffEditorFactory.fake.ts`; `diffEditorFactory.test.ts` drives the real `@codemirror/merge` views in jsdom.
