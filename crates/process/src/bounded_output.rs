use std::process::ExitStatus;

/// What a [`BoundedCommand`](crate::BoundedCommand) printed before it exited (whatever its exit
/// code).
#[derive(Debug)]
pub struct BoundedOutput {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    /// Empty when stderr was discarded.
    pub stderr: Vec<u8>,
}

impl BoundedOutput {
    pub fn exited_with(&self, code: i32) -> bool {
        self.status.code() == Some(code)
    }

    /// stderr as text (lossy UTF-8), trimmed.
    pub fn stderr_text(&self) -> String {
        String::from_utf8_lossy(&self.stderr).trim().to_owned()
    }
}
