//! `ProjectClosed` (or events lost) → `SyncWorktreeWatches` (its worktrees are no longer
//! watched), on the blocking pool (it runs git).

use shared::{EventSubscription, SharedError, Subscriber};

use crate::application::handlers::sync_worktree_watches_handler::SyncWorktreeWatchesHandler;
use crate::domain::events::project_closed::ProjectClosed;
use crate::presentation::event_handlers::on_project_opened::sync;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
pub(crate) fn start(
    closed: EventSubscription<ProjectClosed>,
    handler: SyncWorktreeWatchesHandler,
) -> Result<Subscriber, SharedError> {
    let on_lag = handler.clone();
    closed.spawn_subscriber_with_lag(
        "projects: on ProjectClosed",
        move |_| sync(&handler),
        move |_| sync(&on_lag),
    )
}
