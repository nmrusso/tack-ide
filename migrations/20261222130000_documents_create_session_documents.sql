-- Documents module: the files each session wrote, named in an answer or printed (TECHNICAL.md §3.5
-- Documents, §6). `path` is absolute and resolved: it is what gives the session access to that
-- file. A subagent's document is its session's. `kind` is `image`, `markdown`, `table`, `text` or
-- `system`; `origin` is `written`, `named` or `printed`; times are milliseconds. No CHECK on
-- either: new values must not need a table rebuild. A session's rows are written together, its
-- oldest document first, so `rowid` is their order.
CREATE TABLE session_documents (
    project_id TEXT    NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    session_id TEXT    NOT NULL REFERENCES sessions (id) ON DELETE CASCADE,
    path       TEXT    NOT NULL,
    kind       TEXT    NOT NULL,
    origin     TEXT    NOT NULL,
    first_at   INTEGER NOT NULL,
    last_at    INTEGER NOT NULL,
    PRIMARY KEY (session_id, path)
) STRICT;
