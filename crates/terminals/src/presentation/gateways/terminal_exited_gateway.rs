//! Forwards every `TerminalExited` on the bus to the UI as `TerminalExitedEvent`.

use shared::{EventSubscription, SharedError};
use tauri::{AppHandle, Runtime};
use tauri_specta::Event;

use crate::domain::events::terminal_exited::TerminalExited;
use crate::presentation::gateways::terminal_exited_event::TerminalExitedEvent;

/// Runs on the blocking pool until the bus closes. The event must be mounted
/// (`Builder::mount_events`) first; call inside the app's async runtime.
pub(crate) fn start<R: Runtime>(
    app: AppHandle<R>,
    exits: EventSubscription<TerminalExited>,
) -> Result<(), SharedError> {
    exits.spawn_subscriber("terminals.terminal-exited-gateway", move |exit| {
        if let Err(error) = TerminalExitedEvent::from(exit).emit(&app) {
            tracing::warn!(%error, "cannot emit TerminalExitedEvent");
        }
    })?;
    Ok(())
}
