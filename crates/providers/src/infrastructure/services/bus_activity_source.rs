use std::sync::Arc;

use shared::{EventBus, EventSubscription};

use crate::domain::events::activity_reported::ActivityReported;
use crate::domain::services::activity_source::ActivitySource;

/// `ActivitySource` over the in-process bus the hook listener publishes on.
pub(crate) struct BusActivitySource {
    events: Arc<dyn EventBus<ActivityReported>>,
}

impl BusActivitySource {
    pub(crate) fn new(events: Arc<dyn EventBus<ActivityReported>>) -> Self {
        Self { events }
    }
}

impl ActivitySource for BusActivitySource {
    fn subscribe(&self) -> EventSubscription<ActivityReported> {
        self.events.subscribe()
    }
}
