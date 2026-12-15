use std::sync::Arc;

use shared::{BroadcastEventBus, EventBus, SharedError};

#[derive(Debug, Clone, PartialEq, Eq)]
struct SessionRenamed {
    name: String,
}

fn renamed(name: &str) -> SessionRenamed {
    SessionRenamed { name: name.into() }
}

fn bus(capacity: usize) -> Arc<dyn EventBus<SessionRenamed>> {
    Arc::new(BroadcastEventBus::new(capacity))
}

#[tokio::test]
async fn every_subscriber_receives_a_published_event() {
    let bus = bus(8);
    let mut first = bus.subscribe();
    let mut second = bus.subscribe();

    let delivered = bus.publish(renamed("api"));

    assert_eq!(delivered, 2);
    assert_eq!(first.recv().await, Ok(renamed("api")));
    assert_eq!(second.recv().await, Ok(renamed("api")));
}

#[tokio::test]
async fn publishing_without_subscribers_delivers_to_nobody() {
    let bus = bus(8);
    assert_eq!(bus.publish(renamed("lost")), 0);
}

#[tokio::test]
async fn a_subscriber_only_sees_events_published_after_it_subscribed() {
    let bus = bus(8);
    bus.publish(renamed("before"));
    let mut late = bus.subscribe();
    bus.publish(renamed("after"));

    assert_eq!(late.recv().await, Ok(renamed("after")));
    assert_eq!(late.try_recv(), Ok(None));
}

#[tokio::test]
async fn a_slow_subscriber_is_told_how_many_events_it_missed() {
    let bus = bus(2);
    let mut slow = bus.subscribe();
    for name in ["a", "b", "c", "d"] {
        bus.publish(renamed(name));
    }

    assert_eq!(
        slow.recv().await,
        Err(SharedError::EventBusLagged { skipped: 2 })
    );
    assert_eq!(slow.recv().await, Ok(renamed("c")));
}

#[tokio::test]
async fn a_subscription_ends_when_the_bus_is_dropped() {
    let bus = bus(8);
    let mut subscription = bus.subscribe();
    drop(bus);

    assert_eq!(subscription.recv().await, Err(SharedError::EventBusClosed));
}

#[test]
fn a_subscriber_on_its_own_thread_waits_until_the_bus_is_gone() {
    let bus = bus(8);
    let mut subscriber = bus.subscribe();
    let received = std::thread::spawn(move || {
        let mut names = Vec::new();
        loop {
            match subscriber.blocking_recv() {
                Ok(event) => names.push(event.name),
                Err(SharedError::EventBusClosed) => return names,
                Err(error) => panic!("unexpected {error:?}"),
            }
        }
    });

    bus.publish(renamed("one"));
    bus.publish(renamed("two"));
    drop(bus);

    assert_eq!(received.join().expect("joined"), ["one", "two"]);
}
