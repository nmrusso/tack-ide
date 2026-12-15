use std::sync::Arc;
use std::time::Duration;

use shared::{Clock, FixedClock, SystemClock, Timestamp};

#[test]
fn the_system_clock_reads_the_current_time() {
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let first = clock.now();
    let second = clock.now();
    // 2024-01-01T00:00:00Z in milliseconds.
    assert!(first.as_millis() > 1_704_067_200_000);
    assert!(second >= first);
}

#[test]
fn a_fixed_clock_returns_the_time_it_was_given() {
    let clock = FixedClock::new(Timestamp::from_millis(42));
    assert_eq!(clock.now(), Timestamp::from_millis(42));
    assert_eq!(clock.now(), Timestamp::from_millis(42));
}

#[test]
fn a_fixed_clock_can_be_set_and_advanced() {
    let clock = FixedClock::new(Timestamp::from_millis(1_000));
    clock.advance(Duration::from_millis(500));
    assert_eq!(clock.now(), Timestamp::from_millis(1_500));
    clock.set(Timestamp::from_millis(7));
    assert_eq!(clock.now(), Timestamp::from_millis(7));
}

#[test]
fn a_fixed_clock_is_usable_behind_the_port() {
    let fixed = Arc::new(FixedClock::new(Timestamp::from_millis(10)));
    let clock: Arc<dyn Clock> = fixed.clone();
    fixed.advance(Duration::from_secs(1));
    assert_eq!(clock.now(), Timestamp::from_millis(1_010));
}
