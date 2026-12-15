-- Settings module: one JSON value per key (TECHNICAL.md §6, §6.1). `schema_version` is the
-- version of the value's shape; older values are upgraded on read and rewritten.
CREATE TABLE settings (
    key            TEXT    NOT NULL PRIMARY KEY,
    value_json     TEXT    NOT NULL,
    schema_version INTEGER NOT NULL CHECK (schema_version >= 1)
) STRICT;
