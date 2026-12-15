-- Sessions module: session sets, a project's sessions put away under a name to bring back later
-- (TECHNICAL.md §3.5 Session sets, §6). `entries` is JSON
-- `{"schema_version": 1, "entries": [{name, provider, launch_options, cwd, worktree,
-- conversation_id, layout_slot, session_id}]}` (one per session, in tab order; `launch_options`
-- is the Provider module's `LaunchOptionsView` shape). `layout` is the UI's pane arrangement,
-- opaque JSON. Timestamps are milliseconds.
CREATE TABLE session_sets (
    id         TEXT    NOT NULL PRIMARY KEY,
    project_id TEXT    NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    name       TEXT    NOT NULL,
    entries    TEXT    NOT NULL,
    layout     TEXT    NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
) STRICT;

CREATE INDEX session_sets_by_project ON session_sets (project_id);
