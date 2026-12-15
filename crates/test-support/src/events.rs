use std::time::Duration;

use shared::EventSubscription;

use crate::waiting::eventually_some;

/// Every event already published on `subscription`, oldest first (a subscription records what
/// its bus published since it subscribed).
pub fn drain<E: Clone>(subscription: &mut EventSubscription<E>) -> Vec<E> {
    let mut events = Vec::new();
    while let Some(event) = subscription.try_recv().expect("open bus") {
        events.push(event);
    }
    events
}

/// The next event on `subscription`, waiting up to `timeout` for it.
pub fn next_event<E: Clone>(
    subscription: &mut EventSubscription<E>,
    timeout: Duration,
) -> Option<E> {
    eventually_some(timeout, || subscription.try_recv().expect("open bus"))
}

/// The first event `found` accepts (what it extracted), waiting up to `timeout`; the events
/// before it are consumed.
pub fn wait_for_event<E: Clone, T>(
    subscription: &mut EventSubscription<E>,
    timeout: Duration,
    mut found: impl FnMut(E) -> Option<T>,
) -> Option<T> {
    eventually_some(timeout, || {
        while let Some(event) = subscription.try_recv().expect("open bus") {
            if let Some(value) = found(event) {
                return Some(value);
            }
        }
        None
    })
}
