// Allowed: wiring may hand the process kernel's pieces to the adapters.
use std::time::Duration;

pub fn git_timeout(command: &process::BoundedCommand) -> Duration {
    command.timeout()
}
