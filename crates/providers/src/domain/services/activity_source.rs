use shared::EventSubscription;

use crate::domain::events::activity_reported::ActivityReported;

/// Port: where the activity of every session's CLI comes from (TECHNICAL.md §3.5 Provider,
/// Status). Claude hooks arrive through `tack-hook` and the app's hook socket.
///
/// Consumers (session status, subagents) subscribe and route each `ActivityReported` by its
/// `session_id`.
pub trait ActivitySource: Send + Sync {
    /// The activity reported from now on.
    fn subscribe(&self) -> EventSubscription<ActivityReported>;
}
