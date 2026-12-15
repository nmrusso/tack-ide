//! The Runs module against real resources: a temporary SQLite database, temporary folders, real
//! processes in real PTYs (the Terminal module), real TCP ports. The preview host is a fake: the
//! child webviews are the desktop app's.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod detection_bounds;
mod preview_files;
mod real_modules;
