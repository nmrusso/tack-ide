//! `SessionStatusChanged` (Session module) → `TrackSessionWaiting`.

use sessions::SessionEvent;
use shared::{EventSubscription, SharedError, Subscriber};

use crate::application::commands::track_session_waiting_command::TrackSessionWaitingCommand;
use crate::application::handlers::track_session_waiting_handler::TrackSessionWaitingHandler;

/// Runs until the bus closes.
pub(crate) fn start(
    events: EventSubscription<SessionEvent>,
    handler: TrackSessionWaitingHandler,
) -> Result<Subscriber, SharedError> {
    events.spawn_subscriber("inbox-on-session-status-changed", move |event| {
        if let SessionEvent::StatusChanged(changed) = event {
            handler.handle(TrackSessionWaitingCommand {
                session_id: changed.session_id,
                waiting: changed.waits_for_user(),
            });
        }
    })
}
