use std::io;
use std::time::Duration;

use shared::{FirstTick, PeriodicJob};

use crate::application::commands::detect_stalled_agents_command::DetectStalledAgentsCommand;
use crate::application::handlers::detect_stalled_agents_handler::DetectStalledAgentsHandler;

/// Runs `DetectStalledAgents` every `every` on its own thread until stopped (or dropped).
pub(crate) struct StallDetectionJob {
    job: PeriodicJob,
}

impl StallDetectionJob {
    pub(crate) fn start(handler: DetectStalledAgentsHandler, every: Duration) -> io::Result<Self> {
        let job = PeriodicJob::start(
            "agents-stall-detection",
            every,
            FirstTick::AfterInterval,
            move || {
                handler.handle(DetectStalledAgentsCommand);
            },
        )?;
        Ok(Self { job })
    }

    /// Ends the job and waits for its thread (and a check under way). Idempotent.
    pub(crate) fn stop(&self) {
        self.job.stop();
    }
}
