//! The Settings module on a temporary SQLite database (`SqliteSettingsRepository` through
//! `wiring`), never the real data dir.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::float_cmp,
    reason = "the asserted numbers are parsed or copied exactly, never computed"
)]

mod app_settings;
mod sqlite_settings;
