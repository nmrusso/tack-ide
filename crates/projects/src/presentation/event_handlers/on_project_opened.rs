//! Once at start, then on every `ProjectOpened` (or events lost) → `SyncWorktreeWatches`, on
//! the blocking pool (it runs git).

use shared::{EventSubscription, SharedError, Subscriber};
use tauri::async_runtime::TokioHandle;

use crate::application::commands::sync_worktree_watches_command::SyncWorktreeWatchesCommand;
use crate::application::handlers::sync_worktree_watches_handler::SyncWorktreeWatchesHandler;
use crate::domain::events::project_opened::ProjectOpened;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
pub(crate) fn start(
    opened: EventSubscription<ProjectOpened>,
    handler: SyncWorktreeWatchesHandler,
) -> Result<Subscriber, SharedError> {
    let runtime = TokioHandle::try_current().map_err(|_| SharedError::NoAsyncRuntime)?;
    // The projects a previous run left open are open before any `ProjectOpened`.
    let at_start = handler.clone();
    runtime.spawn_blocking(move || sync(&at_start));
    let on_lag = handler.clone();
    opened.spawn_subscriber_with_lag(
        "projects: on ProjectOpened",
        move |_| sync(&handler),
        move |_| sync(&on_lag),
    )
}

/// Syncs the worktree watches (every project opened or closed, or events lost, means: sync).
pub(crate) fn sync(handler: &SyncWorktreeWatchesHandler) {
    handler.handle(SyncWorktreeWatchesCommand {});
}
