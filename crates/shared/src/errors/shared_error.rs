use thiserror::Error;

/// Base error of the kernel. Module errors wrap it (`#[from]`) when a kernel call fails.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SharedError {
    #[error("invalid id `{value}`")]
    InvalidId { value: String },
    #[error("the event bus is closed")]
    EventBusClosed,
    #[error("the subscriber fell behind and missed {skipped} events")]
    EventBusLagged { skipped: u64 },
    /// A task run on a blocking thread (`run_blocking`) panicked or was cancelled.
    #[error("a blocking task failed: {0}")]
    BlockingTaskFailed(String),
    /// A subscriber was spawned outside a Tokio runtime (`EventSubscription::spawn_subscriber`).
    #[error("no async runtime to run the subscriber on")]
    NoAsyncRuntime,
}
