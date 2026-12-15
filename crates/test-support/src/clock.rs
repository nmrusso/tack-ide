use std::sync::Arc;

use shared::{FixedClock, Timestamp};

/// A clock stopped at `millis` since the epoch, shareable with the handlers under test.
pub fn fixed_clock(millis: i64) -> Arc<FixedClock> {
    Arc::new(FixedClock::new(Timestamp::from_millis(millis)))
}
