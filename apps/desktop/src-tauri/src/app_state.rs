use std::sync::Arc;

use shared::{BroadcastEventBus, Clock, EventBus, SystemClock};

use crate::app_lifecycle_event::AppLifecycleEvent;

/// Tauri managed state of the composition root: the kernel services every module is built with.
///
/// Each module adds its own managed state (its `Handlers`, from its `wiring.rs`); this one only
/// holds what is shared across modules.
pub struct AppState {
    pub clock: Arc<dyn Clock>,
    pub lifecycle_events: Arc<dyn EventBus<AppLifecycleEvent>>,
}

impl AppState {
    /// Production wiring: system clock and in-process broadcast bus.
    pub fn new() -> Self {
        Self::with(
            Arc::new(SystemClock),
            Arc::new(BroadcastEventBus::<AppLifecycleEvent>::default()),
        )
    }

    pub fn with(
        clock: Arc<dyn Clock>,
        lifecycle_events: Arc<dyn EventBus<AppLifecycleEvent>>,
    ) -> Self {
        Self {
            clock,
            lifecycle_events,
        }
    }

    pub fn publish_started(&self) -> usize {
        self.lifecycle_events.publish(AppLifecycleEvent::Started {
            at: self.clock.now(),
        })
    }

    pub fn publish_exiting(&self) -> usize {
        self.lifecycle_events.publish(AppLifecycleEvent::Exiting {
            at: self.clock.now(),
        })
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
