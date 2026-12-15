/// When a `PeriodicJob` runs for the first time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirstTick {
    /// As soon as the job starts, then every interval.
    Immediately,
    /// One interval after the job starts.
    AfterInterval,
}
