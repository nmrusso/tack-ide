//! The Catalog module against the real filesystem and file watching (through `wiring`), on
//! fixture trees: a fake home (`.claude`, `.codex`) and a project. Never the user's own.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod catalog_files;
mod linked_definitions;
mod plugins;
mod support;
mod watching;
