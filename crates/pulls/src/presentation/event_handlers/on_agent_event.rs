//! A subagent started, worked (its active worktree may have changed) or finished (Agents
//! module) → `SyncTrackedWorktrees`, on the blocking pool (it may run git). A burst of events
//! (lost ones included) is one sync: it reads where work is after all of it.

use std::time::Duration;

use agents::AgentEvent;
use shared::{EventSubscription, SharedError};

use crate::application::commands::sync_tracked_worktrees_command::SyncTrackedWorktreesCommand;
use crate::application::handlers::sync_tracked_worktrees_handler::SyncTrackedWorktreesHandler;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
pub(crate) fn start(
    events: EventSubscription<AgentEvent>,
    handler: SyncTrackedWorktreesHandler,
) -> Result<(), SharedError> {
    events.spawn_burst_subscriber("pulls.on_agent_event", Duration::ZERO, move |_burst| {
        handler.handle(SyncTrackedWorktreesCommand {});
    })?;
    Ok(())
}
