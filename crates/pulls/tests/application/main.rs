//! Use cases of the Pulls module against fakes of git, the git state watch, where work
//! happens and the code host. Never the real GitHub.

mod default_branch;
mod fakes;
mod pull_request_for;
mod pull_request_polling;
mod refresh_due_pull_requests;
mod refresh_pull_request;
mod sync_tracked_worktrees;
