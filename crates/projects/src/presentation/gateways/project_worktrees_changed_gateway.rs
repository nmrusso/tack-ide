//! Forwards every `ProjectWorktreesChanged` on the bus to the UI.

use shared::{EventSubscription, SharedError, Subscriber};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::project_worktrees_changed::ProjectWorktreesChanged;
use crate::presentation::gateways::project_worktrees_changed_event::ProjectWorktreesChangedEvent;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
/// The event must be mounted (`Builder::mount_events`) first.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    changes: EventSubscription<ProjectWorktreesChanged>,
) -> Result<Subscriber, SharedError> {
    changes.spawn_subscriber("ui: project-worktrees-changed", move |change| {
        if let Err(error) = ProjectWorktreesChangedEvent::from(&change).emit(&app) {
            tracing::warn!(%error, "cannot emit ProjectWorktreesChangedEvent");
        }
    })
}
