//! A session created, closed, moved or whose work landed in another worktree (Session module)
//! → `SyncTrackedWorktrees`, on the blocking pool (it may run git). A burst of events is one
//! sync (each sync reads where work is now); events lost meanwhile sync too.

use std::time::Duration;

use sessions::SessionEvent;
use shared::{EventBurst, EventSubscription, SharedError};

use crate::application::commands::sync_tracked_worktrees_command::SyncTrackedWorktreesCommand;
use crate::application::handlers::sync_tracked_worktrees_handler::SyncTrackedWorktreesHandler;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
pub(crate) fn start(
    events: EventSubscription<SessionEvent>,
    handler: SyncTrackedWorktreesHandler,
) -> Result<(), SharedError> {
    events.spawn_burst_subscriber("pulls.on_session_event", Duration::ZERO, move |burst| {
        if moves_work(&burst) {
            handler.handle(SyncTrackedWorktreesCommand {});
        }
    })?;
    Ok(())
}

/// Whether work may be somewhere else after `burst` (lost events: maybe).
fn moves_work(burst: &EventBurst<SessionEvent>) -> bool {
    burst.lagged()
        || burst.events().iter().any(|event| {
            matches!(
                event,
                SessionEvent::Created(_)
                    | SessionEvent::Closed(_)
                    | SessionEvent::LocationChanged(_)
                    | SessionEvent::WorkContextChanged(_)
            )
        })
}
