-- Sessions module: what a session set is (TECHNICAL.md §3.5 Session sets, §6): `group`, a
-- project's sessions put away together under a name, or `single`, one session saved for later.
-- A group may hold one session too, so the number of entries does not tell them apart. Every set
-- saved until now is a group. No CHECK: new values must not need a table rebuild.
ALTER TABLE session_sets ADD COLUMN kind TEXT NOT NULL DEFAULT 'group';
