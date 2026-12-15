-- Projects module: the folders the user opened (TECHNICAL.md §6).
-- Ids are UUID v7 text; timestamps are milliseconds since the Unix epoch (UTC).
-- worktree_mode, worktree_name_template and workflow_profile arrive with their features.
CREATE TABLE projects (
    id             TEXT    NOT NULL PRIMARY KEY,
    path           TEXT    NOT NULL UNIQUE,
    name           TEXT    NOT NULL,
    is_open        INTEGER NOT NULL CHECK (is_open IN (0, 1)),
    created_at     INTEGER NOT NULL,
    last_opened_at INTEGER NOT NULL
) STRICT;

CREATE INDEX projects_by_last_opened_at ON projects (last_opened_at DESC);
