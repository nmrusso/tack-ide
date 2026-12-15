use std::io;
use std::time::Duration;

use shared::{FirstTick, PeriodicJob};

use crate::application::commands::poll_session_locations_command::PollSessionLocationsCommand;
use crate::application::handlers::poll_session_locations_handler::PollSessionLocationsHandler;

/// Every `every`, `PollSessionLocations`: follows the CLIs whose reports do not say where they
/// work with every step (Codex) through their process's folder (TECHNICAL.md §3.5 Project,
/// Following the session, signal 3). Runs on a thread of its own until stopped (or dropped).
pub(crate) struct SessionLocationJob {
    job: PeriodicJob,
}

impl SessionLocationJob {
    pub(crate) fn start(handler: PollSessionLocationsHandler, every: Duration) -> io::Result<Self> {
        let job = PeriodicJob::start(
            "session-location",
            every,
            FirstTick::AfterInterval,
            move || handler.handle(PollSessionLocationsCommand {}),
        )?;
        Ok(Self { job })
    }

    /// Ends the job and waits for a poll under way. Idempotent.
    pub(crate) fn stop(&self) {
        self.job.stop();
    }
}
