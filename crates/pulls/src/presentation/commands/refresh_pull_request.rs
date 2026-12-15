use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::refresh_pull_request_command::RefreshPullRequestCommand;
use crate::application::mappers::pull_request_view::PullRequestView;
use crate::presentation::commands::pulls_command_error::PullsCommandError;
use crate::wiring::PullHandlers;

/// Asks GitHub about the pull request of the branch a worktree is on, now, and returns what is
/// known then (`null` like `pullRequestFor`); news also arrives as `pullRequestChanged`.
#[tauri::command]
pub async fn refresh_pull_request(
    pulls: State<'_, PullHandlers>,
    command: RefreshPullRequestCommand,
) -> Result<Option<PullRequestView>, PullsCommandError> {
    let handler = pulls.refresh_pull_request.clone();
    // Runs git and gh: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, PullsCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
