-- Runs module: run configurations saved per project (TECHNICAL.md §3.5 Runs, §6): the user's own
-- (`key` `user:<uuid>`, `origin` `user`) and the user's changes of detected ones (`key` as
-- detected, e.g. `package:dev`; `origin` `package`, `cargo`, `make` or `compose`). `cwd` is
-- relative to the worktree; `env_json` is a JSON array of `[name, value]` pairs; `port_var` and
-- `default_port` are both set or both NULL. Rows are listed in insertion order (`rowid`). No
-- CHECK on `origin`: new values must not need a table rebuild.
CREATE TABLE run_configurations (
    project_id   TEXT    NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    key          TEXT    NOT NULL,
    name         TEXT    NOT NULL,
    command      TEXT    NOT NULL,
    cwd          TEXT    NOT NULL,
    env_json     TEXT    NOT NULL,
    port_var     TEXT,
    default_port INTEGER,
    url_pattern  TEXT,
    origin       TEXT    NOT NULL,
    PRIMARY KEY (project_id, key)
) STRICT;
