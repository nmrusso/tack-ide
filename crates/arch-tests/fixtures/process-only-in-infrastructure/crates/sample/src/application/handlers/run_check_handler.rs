// Offender: a handler running a child process itself instead of going through a port.
use std::time::Duration;

use process::BoundedCommand;

pub(crate) struct RunCheckHandler;

impl RunCheckHandler {
    pub(crate) fn handle(&self) -> bool {
        BoundedCommand::new("check", Duration::from_secs(1)).run().is_ok()
    }
}
