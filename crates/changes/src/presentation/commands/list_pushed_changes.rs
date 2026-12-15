use std::path::PathBuf;

use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::follow_changes_command::FollowChangesCommand;
use crate::application::handlers::follow_changes_handler::FollowChangesHandler;
use crate::application::handlers::list_pushed_changes_handler::ListPushedChangesHandler;
use crate::application::mappers::pushed_changes_view::PushedChangesView;
use crate::application::queries::list_pushed_changes_query::ListPushedChangesQuery;
use crate::presentation::commands::changes_command_error::ChangesCommandError;
use crate::wiring::ChangesHandlers;

/// The files of a pull request as pushed: `branch` against where it left `base`, both as this
/// repository last pushed or fetched them. Nothing is fetched: `isOutdated` says when `headCommit`
/// (the host's) is not here. The worktree is followed from then on (`FollowChanges`):
/// `changesUpdatedEvent` fires by itself after a push, a fetch or a commit.
#[tauri::command]
pub async fn list_pushed_changes(
    changes: State<'_, ChangesHandlers>,
    query: ListPushedChangesQuery,
) -> Result<PushedChangesView, ChangesCommandError> {
    let list = changes.list_pushed_changes.clone();
    let follow = changes.follow_changes.clone();
    // Runs git: keep it off the async workers.
    shared::run_blocking(move || list_and_follow(&list, &follow, query))
        .await
        .report_failure()
}

/// Lists what was pushed, then follows the worktree it was read from (a follow that fails is only
/// logged).
fn list_and_follow(
    list: &ListPushedChangesHandler,
    follow: &FollowChangesHandler,
    query: ListPushedChangesQuery,
) -> Result<PushedChangesView, ChangesCommandError> {
    let pushed = list.handle(query)?;
    let root = PathBuf::from(&pushed.root);
    if let Err(error) = follow.handle(FollowChangesCommand { root }) {
        tracing::warn!(%error, root = %pushed.root, "the pushed changes shown will not refresh by themselves");
    }
    Ok(pushed)
}
