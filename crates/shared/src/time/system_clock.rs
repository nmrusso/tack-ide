use std::time::SystemTime;

use crate::time::clock::Clock;
use crate::time::timestamp::Timestamp;

/// `Clock` backed by the operating system's wall clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_system_time(SystemTime::now())
    }
}
