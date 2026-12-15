//! Use cases of the Workflows module against in-memory fakes of its ports.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod create_workflow_profile;
mod errors;
mod fakes;
mod features;
mod known_roots;
mod list_artifacts;
mod list_plans_across_worktrees;
mod listing_limits;
mod read_artifact_document;
mod read_plan_progress;
mod read_task_lists;
mod resolve_session_workflow;
mod ticket_detection;
mod watch_artifacts;
mod workflow_setup;
