use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::pull_request_view::PullRequestView;
use crate::application::queries::pull_request_for_query::PullRequestForQuery;
use crate::presentation::commands::pulls_command_error::PullsCommandError;
use crate::wiring::PullHandlers;

/// The pull request of the branch a worktree is on (GitHub through `gh`): what is known when
/// fresher than a minute, else asked now. `null` for a folder outside git, a detached `HEAD`,
/// or when GitHub never answered; changes arrive as `pullRequestChanged`.
#[tauri::command]
pub async fn pull_request_for(
    pulls: State<'_, PullHandlers>,
    query: PullRequestForQuery,
) -> Result<Option<PullRequestView>, PullsCommandError> {
    let handler = pulls.pull_request_for.clone();
    // Runs git and gh: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, PullsCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
