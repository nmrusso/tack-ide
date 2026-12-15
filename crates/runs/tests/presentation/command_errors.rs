//! What a runs command rejects with: the module error's cause reaches the message the command
//! logs and the UI shows.

use std::io;

use runs::{RunCommandError, RunError, RunErrorKind, RunId};
use shared::FailureCause;

#[test]
fn a_file_failure_s_message_names_its_io_cause() {
    let cause = io::Error::new(io::ErrorKind::StorageFull, "no space left on device");

    let error = RunCommandError::from(RunError::Files(FailureCause::new(cause)));

    assert_eq!(error.kind, RunErrorKind::Files);
    assert_eq!(error.message, "file failure: no space left on device");
}

#[test]
fn a_missing_run_is_named_by_its_id() {
    let run_id = RunId::new();

    let error = RunCommandError::from(RunError::RunNotFound(run_id));

    assert_eq!(error.kind, RunErrorKind::RunNotFound);
    assert_eq!(error.message, format!("run {run_id} not found"));
}
