# M5b — Changes: diff viewer

Goal: see what changed in a working directory (uncommitted and on the branch vs its base) and across all worktrees of the repo, file by file, side by side or unified.

Doc refs: TECHNICAL.md §1.1 (R15), §3.5 Changes, §5 (Changes tab, F7).

Scope notes: standalone module taking a directory (for now the active project root) plus a "repo overview" listing all worktrees via `git worktree list`. Session-following comes in M4. UI strings in `src/changes/i18n/{en,es}.ts`.

## Acceptance
- [x] Given a git directory, When the Changes tab opens, Then it lists changed files in two groups — uncommitted (working tree vs HEAD, including untracked) and on the branch (HEAD vs merge-base with the base branch, default `main`) — with status (A/M/D/R) and `+n −m`.
- [x] Given a changed file, When I select it, Then a diff opens (side by side / unified toggle, language highlighting, `F7`/`Shift+F7` to navigate hunks).
- [x] Given a repo with several worktrees, When I open the overview, Then I see each worktree's changes grouped by worktree, and files modified in two or more worktrees are flagged as at risk.
- [x] Given two worktrees, When I compare them, Then I see the diff between them (committed via `git diff A B`, uncommitted via file contents).
- [x] Given a non-git folder, Then the tab explains there is nothing to compare.
- [x] Gate green.

## Tasks
- [x] T1 Build the `changes` module (backend) — agent: rust-feature-builder
  - Scope: `crates/changes`: port `GitDiffReader` (impl via `git` CLI: status --porcelain=v2 -z, diff --name-status/--numstat -z, merge-base, show rev:path, worktree list --porcelain), use cases `ListChanges`, `ReadFileAtRevision`, `SetBaseBranch`, `ListWorktreeChanges` (overview + at-risk files), `CompareWorktrees`; Tauri commands; `changes-updated` event on demand (refresh command; watcher integration later).
  - Done when: application tests with fakes; infra tests on temp git repos with worktrees (add/modify/delete/rename/untracked, at-risk detection); gate green.
- [x] T2 Build the Changes UI (`@codemirror/merge`) — agent: ui-feature-builder
  - Depends on: T1
  - Done when: Vitest for grouping, diff open, toggle, hunk navigation, overview at-risk flag; gate green.
