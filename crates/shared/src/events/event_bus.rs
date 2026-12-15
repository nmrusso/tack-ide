use crate::events::event_subscription::EventSubscription;

/// Port: in-process publish/subscribe of one event type `E`.
///
/// Modules publish their domain events on it and event handlers subscribe to the events of other
/// modules. Inject `Arc<dyn EventBus<SessionRenamed>>`; each module builds the buses of its own
/// events (its `wiring`) and lends them to the modules that subscribe (`TerminalHandlers::exits`).
pub trait EventBus<E>: Send + Sync
where
    E: Clone + Send + 'static,
{
    /// Sends `event` to every current subscriber; returns how many received it.
    fn publish(&self, event: E) -> usize;

    /// A new subscription that sees the events published from now on.
    fn subscribe(&self) -> EventSubscription<E>;
}
