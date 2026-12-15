// Allowed: infrastructure starts child processes through the process kernel.
use std::time::Duration;

use process::{BoundedCommand, BoundedCommandError};

pub(crate) struct CliSessionProbe;

impl CliSessionProbe {
    pub(crate) fn probe(&self) -> Result<bool, BoundedCommandError> {
        let mut command = BoundedCommand::new("claude", Duration::from_secs(5));
        command.arg("--version");
        command.run().map(|output| output.status.success())
    }
}
