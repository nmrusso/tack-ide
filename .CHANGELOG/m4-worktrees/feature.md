# M4 — feature notes

- Attribution follows work, not only the session's cwd: a session that delegates to a subagent in a worktree must still show that worktree.
- Longest-prefix match against the project's worktree list; the main worktree is the fallback for paths under the root that are in no linked worktree.
- Auto context: selected subagent's worktree > session's active worktree > session cwd.
