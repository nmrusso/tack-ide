//! Pulls module (TECHNICAL.md §3.5 Pull requests): the pull request of the branch
//! each session and subagent works on, its CI checks and its review state, from GitHub through
//! the `gh` CLI the user already has (the app stores no token). Read-only: it never merges,
//! comments or pushes.
//!
//! - Tracking: the worktrees work happens in — every open session's active worktree (else its
//!   folder) and every listed subagent's, ended ones included until the user clears them
//!   (`WorkLocations`, over the Session and Agents modules' contracts) — synced on their events (`SyncTrackedWorktrees`). Each tracked
//!   worktree's branch is read with the Changes module's `Git` and, while someone works there,
//!   its refs and `HEAD` are watched with its `GitStateWatcher`. A worktree removed meanwhile
//!   keeps the branch it was on. A detached `HEAD` or the repository's default branch
//!   (`Git::default_branch`) is never looked up.
//! - Refresh (`PullRequestTracker`'s rules): per branch `(repo, branch)` — however many
//!   worktrees are on it — every 60 s while tracked, ~2 s after a git change of its repository
//!   (a push, a commit; at most every 10 s), at once when a worktree lands on it, and on demand
//!   (`refresh_pull_request`). A branch only ended subagents were on is asked about once they
//!   end, then every 5 min (every 60 s while its checks run), whatever its repository does,
//!   until its pull request is merged or closed. A job runs `RefreshDuePullRequests` every 2 s.
//! - Calls: once per branch at a time (a second asker waits for the first answer), at most 4
//!   `gh` processes at a time, none for a minute (doubling up to 15) after a rate limit. `gh`
//!   runs in the worktree with no prompts and a timeout, its process group killed past it.
//! - `gh` missing, not logged in, or a repository without a GitHub remote is an `availability`
//!   (never an error): `pull-request-changed` carries it like a status.
//! - `pullRequestFor({worktreePath})` answers what is known (asked when older than a minute);
//!   `PullRequestChanged` (`pull-request-changed`) announces news, naming the tracked worktrees
//!   on the branch.
//!
//! Contract: the event, the ports, the commands/query, the views, the domain model and types
//! they name, the Tauri commands and `wiring`.
//! `RefreshDuePullRequestsCommand` and `SyncTrackedWorktreesCommand` (the polling job's and the
//! event handlers') are exported only with the `test-support` feature.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

#[cfg(any(test, feature = "test-support"))]
pub use application::commands::refresh_due_pull_requests_command::RefreshDuePullRequestsCommand;
pub use application::commands::refresh_pull_request_command::RefreshPullRequestCommand;
#[cfg(any(test, feature = "test-support"))]
pub use application::commands::sync_tracked_worktrees_command::SyncTrackedWorktreesCommand;
pub use application::mappers::check_state_view::CheckStateView;
pub use application::mappers::checks_state_view::ChecksStateView;
pub use application::mappers::host_availability_view::HostAvailabilityView;
pub use application::mappers::review_decision_view::ReviewDecisionView;
pub use application::ports::code_host::CodeHost;
pub use application::ports::work_locations::WorkLocations;
pub use application::queries::pull_request_for_query::PullRequestForQuery;
pub use domain::events::pull_request_changed::PullRequestChanged;
pub use domain::model::branch_key::BranchKey;
pub use domain::model::pull_request_check::PullRequestCheck;
pub use domain::model::pull_request_status::PullRequestStatus;
pub use domain::types::check_state::CheckState;
pub use domain::types::checks_state::ChecksState;
pub use domain::types::host_answer::HostAnswer;
pub use domain::types::host_availability::HostAvailability;
pub use domain::types::mergeable::Mergeable;
pub use domain::types::pull_request_state::PullRequestState;
pub use domain::types::pulls_error::PullsError;
pub use domain::types::review_decision::ReviewDecision;
pub use domain::types::work_location::WorkLocation;
pub use domain::types::work_state::WorkState;
pub use presentation::commands::pull_request_for::pull_request_for;
pub use presentation::commands::refresh_pull_request::refresh_pull_request;
