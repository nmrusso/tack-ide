//! Adapters of the Resources module against real resources: a folder laid out like `/proc`, the
//! live process table (`/proc` on Linux, `libproc` on macOS, `sysinfo` on Windows), and the
//! sampling job's thread.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod live_process_stats;
mod proc_fs_process_stats;
mod sampling_job;
