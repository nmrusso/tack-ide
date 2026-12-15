use std::time::Duration;

/// Stop every running request (the app is exiting, or its page reloaded), waiting up to
/// `wait_for_end` for their CLIs to be gone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancelAllAssistsCommand {
    pub wait_for_end: Duration,
}
