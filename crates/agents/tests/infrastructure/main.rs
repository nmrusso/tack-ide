//! Agents module adapters against the real thing: transcript files in a temp dir (synthetic
//! JSONL shaped like `claude 2.1.346`'s), `notify` on them, the stall job's thread, and the
//! silence notifier over the Session module's OS notifier.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod silence_notifier;
mod stall_detection_job;
mod support;
mod transcript_reader;
mod transcript_watcher;
