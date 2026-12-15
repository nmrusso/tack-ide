use crate::errors::shared_error::SharedError;

/// Runs a synchronous use case on a blocking thread and waits for it, from async code (the Tauri
/// commands): handlers are synchronous and may block on the disk, git or the database, so none
/// runs on the async workers. Call it inside a Tokio runtime (Tauri's, in a command).
///
/// Its error stays the task's; the command reports the result at its boundary
/// (`ReportCommandFailure::report_failure`), so the failure is logged with the command's name. A
/// task that panicked or was cancelled is `SharedError::BlockingTaskFailed`, through the error's
/// `From<SharedError>` (`command_error!` declares it).
///
/// Not to be confused with `storage::block_on_storage`, the other direction: a synchronous
/// repository waiting on an async `sqlx` query.
///
/// # Errors
///
/// The task's own error; `SharedError::BlockingTaskFailed` (converted) when it panicked or was
/// cancelled.
pub async fn run_blocking<T, E, F>(task: F) -> Result<T, E>
where
    T: Send + 'static,
    E: From<SharedError> + Send + 'static,
    F: FnOnce() -> Result<T, E> + Send + 'static,
{
    tokio::task::spawn_blocking(task)
        .await
        .map_err(|error| E::from(SharedError::BlockingTaskFailed(error.to_string())))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    enum Failure {
        Task(&'static str),
        Kernel(SharedError),
    }

    impl From<SharedError> for Failure {
        fn from(error: SharedError) -> Self {
            Self::Kernel(error)
        }
    }

    #[tokio::test]
    async fn returns_what_the_task_returns() {
        let done: Result<u8, Failure> = run_blocking(|| Ok(7)).await;
        assert_eq!(done, Ok(7));
        let failed: Result<u8, Failure> = run_blocking(|| Err(Failure::Task("no"))).await;
        assert_eq!(failed, Err(Failure::Task("no")));
    }

    #[tokio::test]
    async fn a_task_that_panics_is_a_kernel_failure() {
        let panicked: Result<u8, Failure> = run_blocking(|| panic!("boom")).await;
        assert!(matches!(
            panicked,
            Err(Failure::Kernel(SharedError::BlockingTaskFailed(_)))
        ));
    }
}
