# M5b — Changes: diff viewer

## Context
Agents change code fast and in several worktrees at once. The diff viewer (R15) is the main way to
understand what an agent did: what is uncommitted, what is on its branch, and where two worktrees
are about to collide.

## Behavior
- The Changes tab takes a directory (the active project root for now; it follows the session in M4)
  and lists its changed files in two groups: **uncommitted** (working tree vs `HEAD`, untracked
  included, ignored excluded) and **on the branch** (`HEAD` vs its merge-base with the base branch).
  Each file shows its status (A/M/D/R) and `+n −m`; binary files show no counts.
- The base branch is `main` by default, looked up locally and then as `origin/main`. It can be changed
  per repository (every worktree of the repo shares it). Without a base, the branch group is empty.
- Selecting a file opens its diff side by side or unified; each side is read on demand (the file at a
  revision, or on disk). Binary and oversized (> 2 MiB) files are not shown.
- The overview lists every worktree of the repository with its changes. A file changed (uncommitted
  or on the branch) in two or more worktrees is flagged **at risk**. Worktrees whose folder is gone
  are listed as unavailable.
- Two worktrees can be compared: what their commits differ in (`git diff <left head> <right head>`)
  and, for files uncommitted in either, what differs on disk.
- A folder outside git tells the user there is nothing to compare.
- A refresh announces `changes-updated` so every open view reloads (the file watcher and hooks will
  trigger it later).

## Acceptance Criteria
See PLAN.md › Acceptance (same lines).

## Key Decisions
- The `git` CLI with machine-readable output (`-z`, `--porcelain=v2`) behind the `GitDiffReader` port,
  not libgit2: same behavior as the git the agents use, no native dependency.
- Every git call runs with `GIT_OPTIONAL_LOCKS=0` (the app never takes `index.lock` from an agent),
  no external diff/textconv drivers, no prompts, a timeout that kills its process group, and with
  `GIT_DIR`-style overrides removed.
- File contents at a revision come from `ls-tree` + `cat-file blob` (exact bytes, size known before
  reading, no `rev:path` parsing). Paths and revisions are validated so they are never read as options
  and never leave the worktree (symlinks included).
- The base branch lives in memory per repository until the Settings module persists it.
- At-risk detection is a domain rule on `RepositoryOverview`: same relative path touched in two or
  more worktrees (old paths of renames included).
