-- Projects module: whether new sessions get their own worktree (`off`, `create`, `ask`) and how
-- it is named (TECHNICAL.md §3.5 Project, §6). Rows of an older app: `off`, named after the
-- session. No CHECK on `worktree_mode`: new values must not need a table rebuild.
ALTER TABLE projects ADD COLUMN worktree_mode TEXT NOT NULL DEFAULT 'off';
ALTER TABLE projects ADD COLUMN worktree_name_template TEXT NOT NULL DEFAULT '{session}';
