-- Sessions module: the worktree each session works in (TECHNICAL.md §3.5 Session, "Location";
-- §6): the linked worktree its main agent last moved into, by folder, so that its pull request
-- stays followed after a restart, where it comes back at its launch folder. NULL: it never
-- moved into one, it was closed, or an older app saved it.
ALTER TABLE sessions ADD COLUMN work_worktree TEXT;
