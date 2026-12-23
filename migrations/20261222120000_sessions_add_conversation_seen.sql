-- Sessions module: whether the app saw a conversation in the CLI session each session resumes
-- (`provider_session_id`): a turn started in it, or its CLI resumed it (TECHNICAL.md §3.5
-- Provider, "A conversation that does not exist"; §6). It goes back to 0 when that id changes. A
-- session with one is always resumed; without one, Claude's files say whether there is any. The
-- ones saved before this migration have none seen.
ALTER TABLE sessions ADD COLUMN conversation_seen INTEGER NOT NULL DEFAULT 0
    CHECK (conversation_seen IN (0, 1));
