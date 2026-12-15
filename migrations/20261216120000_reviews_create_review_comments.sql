-- Reviews module: comments on lines of a diff, for the agent that made the change (TECHNICAL.md
-- §3.5 Changes, §6). A comment belongs to a session (and its project) and, when the work is a
-- subagent's, names it (`subagent_id`, Claude's `agent_id`). `worktree_path` is the root of the
-- worktree the diff is of; `file` is relative to it. `side` is `old` or `new`; lines are 1-based
-- and inclusive; `snippet` is the commented lines as they were. `state` is `draft`, `outdated` or
-- `sent` (then `sent_at` is set). No CHECK on `side` or `state`: new values must not need a
-- table rebuild.
CREATE TABLE review_comments (
    id            TEXT    NOT NULL PRIMARY KEY,
    project_id    TEXT    NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    session_id    TEXT    NOT NULL REFERENCES sessions (id) ON DELETE CASCADE,
    subagent_id   TEXT,
    worktree_path TEXT    NOT NULL,
    file          TEXT    NOT NULL,
    side          TEXT    NOT NULL,
    start_line    INTEGER NOT NULL,
    end_line      INTEGER NOT NULL,
    snippet       TEXT    NOT NULL,
    body          TEXT    NOT NULL,
    state         TEXT    NOT NULL,
    created_at    INTEGER NOT NULL,
    sent_at       INTEGER
) STRICT;

-- A context's comments (a session on a worktree), and a worktree's unsent ones (re-anchoring).
CREATE INDEX review_comments_by_context ON review_comments (session_id, worktree_path);
CREATE INDEX review_comments_by_worktree ON review_comments (worktree_path, state);
