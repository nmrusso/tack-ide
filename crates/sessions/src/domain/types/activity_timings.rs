use std::time::Duration;

/// How long the activity rules wait (configurable; the defaults are the product's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivityTimings {
    /// A session whose status follows its output (Codex) and printed nothing for this long
    /// after working is idle. Output this soon after a report is the CLI redrawing, not work.
    pub quiet_before_idle: Duration,
    /// A Claude session working (per its hooks) whose terminal printed nothing for this long is
    /// idle: Claude animates a spinner while it works, so silence means the turn stopped without
    /// a hook (interrupted with Esc). The next hook still sets the status.
    pub spinner_quiet_before_idle: Duration,
    /// Turning idle after working at least this long asks for the user's attention.
    pub finished_after: Duration,
}

impl ActivityTimings {
    pub const DEFAULT_QUIET_BEFORE_IDLE: Duration = Duration::from_secs(3);
    pub const DEFAULT_SPINNER_QUIET_BEFORE_IDLE: Duration = Duration::from_secs(10);
    pub const DEFAULT_FINISHED_AFTER: Duration = Duration::from_secs(30);
}

impl Default for ActivityTimings {
    fn default() -> Self {
        Self {
            quiet_before_idle: Self::DEFAULT_QUIET_BEFORE_IDLE,
            spinner_quiet_before_idle: Self::DEFAULT_SPINNER_QUIET_BEFORE_IDLE,
            finished_after: Self::DEFAULT_FINISHED_AFTER,
        }
    }
}
