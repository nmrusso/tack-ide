use std::path::PathBuf;

use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::follow_changes_command::FollowChangesCommand;
use crate::application::handlers::follow_changes_handler::FollowChangesHandler;
use crate::application::handlers::read_worktree_file_status_handler::ReadWorktreeFileStatusHandler;
use crate::application::mappers::worktree_file_status_view::WorktreeFileStatusView;
use crate::application::queries::read_worktree_file_status_query::ReadWorktreeFileStatusQuery;
use crate::presentation::commands::changes_command_error::ChangesCommandError;
use crate::wiring::ChangesHandlers;

/// The git status of every file that is not clean in the worktree `root` is in (paths relative
/// to the worktree root the answer names), for the file tree's colors; `truncated` past 5000.
/// A folder outside git rejects with kind `notAGitRepository`. The worktree is followed from then
/// on (`FollowChanges`): `changesUpdatedEvent` fires by itself when its index, `HEAD`, refs or
/// files change, and the status should be read again.
#[tauri::command]
pub async fn worktree_file_status(
    changes: State<'_, ChangesHandlers>,
    query: ReadWorktreeFileStatusQuery,
) -> Result<WorktreeFileStatusView, ChangesCommandError> {
    let read = changes.read_worktree_file_status.clone();
    let follow = changes.follow_changes.clone();
    // Runs git: keep it off the async workers.
    shared::run_blocking(move || read_and_follow(&read, &follow, query))
        .await
        .report_failure()
}

/// Reads the file status, then follows the worktree read (a follow that fails is only logged).
fn read_and_follow(
    read: &ReadWorktreeFileStatusHandler,
    follow: &FollowChangesHandler,
    query: ReadWorktreeFileStatusQuery,
) -> Result<WorktreeFileStatusView, ChangesCommandError> {
    let status = read.handle(query)?;
    if let Err(error) = follow.handle(FollowChangesCommand {
        root: PathBuf::from(&status.root),
    }) {
        tracing::warn!(%error, root = %status.root, "the file status shown will not refresh by itself");
    }
    Ok(status)
}
