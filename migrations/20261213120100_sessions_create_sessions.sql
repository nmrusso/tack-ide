-- Sessions module: agent sessions and their CLI's own session id (TECHNICAL.md §6).
-- `status` is the lifecycle (`starting`, `running`, `exited`, `failed`) with its detail in
-- `exit_code` / `failure_message`; `closed_at` is set only when the user closed it.
-- No CHECK on `provider` or `status`: new values must not need a table rebuild.
CREATE TABLE sessions (
    id                  TEXT    NOT NULL PRIMARY KEY,
    project_id          TEXT    NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    provider            TEXT    NOT NULL,
    name                TEXT,
    cwd                 TEXT    NOT NULL,
    provider_session_id TEXT,
    status              TEXT    NOT NULL,
    exit_code           INTEGER,
    failure_message     TEXT,
    tab_order           INTEGER NOT NULL,
    created_at          INTEGER NOT NULL,
    last_active_at      INTEGER NOT NULL,
    closed_at           INTEGER
) STRICT;

CREATE INDEX sessions_by_project ON sessions (project_id);
