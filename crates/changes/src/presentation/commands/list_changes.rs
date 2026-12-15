use std::path::PathBuf;

use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::follow_changes_command::FollowChangesCommand;
use crate::application::handlers::follow_changes_handler::FollowChangesHandler;
use crate::application::handlers::list_changes_handler::ListChangesHandler;
use crate::application::mappers::change_set_view::ChangeSetView;
use crate::application::queries::list_changes_query::ListChangesQuery;
use crate::presentation::commands::changes_command_error::ChangesCommandError;
use crate::wiring::ChangesHandlers;

/// What changed in the worktree `directory` is in: uncommitted (working tree vs `HEAD`,
/// untracked included) and on the branch (`HEAD` vs its merge-base with the base branch).
/// A folder outside git rejects with kind `notAGitRepository`. The worktree listed is followed
/// from then on (`FollowChanges`): `changesUpdatedEvent` fires by itself when its index, `HEAD`,
/// refs or files change.
#[tauri::command]
pub async fn list_changes(
    changes: State<'_, ChangesHandlers>,
    query: ListChangesQuery,
) -> Result<ChangeSetView, ChangesCommandError> {
    let list = changes.list_changes.clone();
    let follow = changes.follow_changes.clone();
    // Runs git: keep it off the async workers.
    shared::run_blocking(move || list_and_follow(&list, &follow, query))
        .await
        .report_failure()
}

/// Lists the changes, then follows the worktree listed (a follow that fails is only logged).
fn list_and_follow(
    list: &ListChangesHandler,
    follow: &FollowChangesHandler,
    query: ListChangesQuery,
) -> Result<ChangeSetView, ChangesCommandError> {
    let changes = list.handle(query)?;
    if let Err(error) = follow.handle(FollowChangesCommand {
        root: PathBuf::from(&changes.root),
    }) {
        tracing::warn!(%error, root = %changes.root, "the changes shown will not refresh by themselves");
    }
    Ok(changes)
}
