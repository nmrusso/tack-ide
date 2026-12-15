//! The composition root's managed state publishes the app lifecycle on its bus, stamped by its clock.

use std::sync::Arc;

use shared::{BroadcastEventBus, EventBus, FixedClock, Timestamp};
use tack_ide_lib::app_lifecycle_event::AppLifecycleEvent;
use tack_ide_lib::app_state::AppState;

#[test]
fn publishes_started_and_exiting_with_the_clock_time() {
    let bus = Arc::new(BroadcastEventBus::<AppLifecycleEvent>::default());
    let mut subscription = bus.subscribe();
    let at = Timestamp::from_millis(1_700_000_000_000);
    let state = AppState::with(Arc::new(FixedClock::new(at)), bus);

    assert_eq!(state.publish_started(), 1);
    assert_eq!(state.publish_exiting(), 1);

    assert_eq!(
        subscription.try_recv().expect("open bus"),
        Some(AppLifecycleEvent::Started { at })
    );
    assert_eq!(
        subscription.try_recv().expect("open bus"),
        Some(AppLifecycleEvent::Exiting { at })
    );
}

#[test]
fn publishing_without_subscribers_is_not_an_error() {
    assert_eq!(AppState::new().publish_started(), 0);
}
