use std::time::Duration;

/// How a `Debouncer` groups its input: a batch is emitted once no item arrived for `quiet`, or
/// `max_delay` after its first item even while items keep coming.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DebounceWindows {
    pub quiet: Duration,
    pub max_delay: Duration,
}

impl DebounceWindows {
    pub const fn new(quiet: Duration, max_delay: Duration) -> Self {
        Self { quiet, max_delay }
    }
}
