//! Use cases of the Settings module with settings in memory.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::float_cmp,
    reason = "the asserted numbers are parsed or copied exactly, never computed"
)]

mod app_settings;
mod assistant_settings;
mod launch_options;
mod ui_language;
