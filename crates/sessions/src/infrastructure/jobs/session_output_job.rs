use std::io;
use std::time::Duration;

use shared::{FirstTick, PeriodicJob};

use crate::application::commands::track_session_output_command::TrackSessionOutputCommand;
use crate::application::handlers::track_session_output_handler::TrackSessionOutputHandler;

/// Every `every`, `TrackSessionOutput`: turns terminal output activity into session status
/// (TECHNICAL.md §3.5 Provider, Status: the fallback for what the CLIs do not report). Runs on
/// a thread of its own until stopped (or dropped).
pub(crate) struct SessionOutputJob {
    job: PeriodicJob,
}

impl SessionOutputJob {
    pub(crate) fn start(handler: TrackSessionOutputHandler, every: Duration) -> io::Result<Self> {
        let job = PeriodicJob::start(
            "session-output",
            every,
            FirstTick::AfterInterval,
            move || handler.handle(TrackSessionOutputCommand {}),
        )?;
        Ok(Self { job })
    }

    /// Ends the job and waits for a tick under way. Idempotent.
    pub(crate) fn stop(&self) {
        self.job.stop();
    }
}
