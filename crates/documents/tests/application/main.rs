//! The Documents module's use cases on fakes of its ports.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod access;
mod codex_folder;
mod fakes;
mod forget_gone_sessions;
mod preview_printed_image;
mod record_printed_path;
mod record_reported_documents;
