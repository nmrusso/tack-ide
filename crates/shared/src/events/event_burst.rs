/// The events of one burst (`EventSubscription::recv_burst`), in publication order, and how many
/// were lost meanwhile because the subscriber fell behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventBurst<E> {
    events: Vec<E>,
    skipped: u64,
}

impl<E> EventBurst<E> {
    pub(crate) const fn new() -> Self {
        Self {
            events: Vec::new(),
            skipped: 0,
        }
    }

    pub(crate) fn push(&mut self, event: E) {
        self.events.push(event);
    }

    pub(crate) const fn skip(&mut self, skipped: u64) {
        self.skipped = self.skipped.saturating_add(skipped);
    }

    pub fn events(&self) -> &[E] {
        &self.events
    }

    pub fn into_events(self) -> Vec<E> {
        self.events
    }

    /// Events lost to lag during the burst.
    pub const fn skipped(&self) -> u64 {
        self.skipped
    }

    /// Whether events were lost: a subscriber that derives state from them should re-read it.
    pub const fn lagged(&self) -> bool {
        self.skipped > 0
    }

    /// Neither an event nor a loss.
    pub(crate) fn is_empty(&self) -> bool {
        self.events.is_empty() && self.skipped == 0
    }
}
