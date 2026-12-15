-- Workflows module: the workflow set for a project in the app (TECHNICAL.md §3.5 Workflows,
-- §6), never in its repository. `mode`: `preset` (a bundled preset, by id), `custom` (a profile
-- in the `.aiside/workflow.toml` format) or `off`. No row: the detected convention applies.
-- No CHECK on `mode` / `preset`: new values must not need a table rebuild.
CREATE TABLE workflow_profiles (
    project_id   TEXT NOT NULL PRIMARY KEY REFERENCES projects (id) ON DELETE CASCADE,
    mode         TEXT NOT NULL,
    preset       TEXT,
    profile_toml TEXT
) STRICT;
