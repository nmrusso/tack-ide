//! The Documents module against real resources: a temporary SQLite database, temporary folders,
//! and the real Session, Agents and Files modules with a fake `codex` in a real PTY (the real
//! CLIs are never run).

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod local_document_files;
mod real_modules;
mod sqlite_documents;
