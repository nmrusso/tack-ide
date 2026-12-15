//! Use cases of the Inbox module against in-memory fakes of its ports (`HookDecisions`,
//! `SubagentDirectory`, `SubagentWaits`, `SessionProviders`), fed with Claude hooks shaped like the payloads
//! recorded from `claude 2.1.346` (`crates/providers/tests/fixtures/claude-2.1.346/`).

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::float_cmp,
    reason = "the asserted numbers are parsed or copied exactly, never computed"
)]

mod answer_pending_request;
mod errors;
mod fakes;
mod forget_session_requests;
mod list_pending_requests;
mod record_request_activity;
mod request_detail;
mod subagent_waits;
mod track_session_waiting;
mod unchanged_requests;
