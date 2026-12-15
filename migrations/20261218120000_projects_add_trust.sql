-- Projects module: whether the user trusts the project's folder (TECHNICAL.md §3.5 Folder trust,
-- §6). New projects start untrusted; the ones saved before this migration stay trusted: the user
-- has been working in them.
ALTER TABLE projects ADD COLUMN trusted INTEGER NOT NULL DEFAULT 0 CHECK (trusted IN (0, 1));
UPDATE projects SET trusted = 1;
