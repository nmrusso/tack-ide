use tokio::sync::broadcast::{self, Sender};

use crate::events::event_bus::EventBus;
use crate::events::event_subscription::EventSubscription;

/// `EventBus` over a tokio broadcast channel. In-memory, so it also serves as the bus in tests.
#[derive(Debug)]
pub struct BroadcastEventBus<E> {
    sender: Sender<E>,
}

impl<E: Clone> BroadcastEventBus<E> {
    /// Events buffered per subscriber before the slowest one starts to lag.
    pub const DEFAULT_CAPACITY: usize = 256;

    /// A bus that buffers up to `capacity` events per subscriber (`capacity` must be > 0).
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self { sender }
    }
}

impl<E: Clone> Default for BroadcastEventBus<E> {
    fn default() -> Self {
        Self::new(Self::DEFAULT_CAPACITY)
    }
}

impl<E> EventBus<E> for BroadcastEventBus<E>
where
    E: Clone + Send + 'static,
{
    fn publish(&self, event: E) -> usize {
        self.sender.send(event).unwrap_or(0)
    }

    fn subscribe(&self) -> EventSubscription<E> {
        EventSubscription::new(self.sender.subscribe())
    }
}
