use std::io;
use std::time::Duration;

use shared::{FirstTick, PeriodicJob};

use crate::application::commands::stop_unused_language_servers_command::StopUnusedLanguageServersCommand;
use crate::application::handlers::stop_unused_language_servers_handler::StopUnusedLanguageServersHandler;

/// Runs `StopUnusedLanguageServers` every `every` on its own thread until stopped (or dropped).
pub(crate) struct UnusedLanguageServersJob {
    job: PeriodicJob,
}

impl UnusedLanguageServersJob {
    pub(crate) fn start(
        handler: StopUnusedLanguageServersHandler,
        every: Duration,
    ) -> io::Result<Self> {
        let job = PeriodicJob::start(
            "lsp-unused-job",
            every,
            FirstTick::AfterInterval,
            move || {
                let stopped = handler.handle(StopUnusedLanguageServersCommand);
                if stopped > 0 {
                    tracing::info!(stopped, "language servers without open documents stopped");
                }
            },
        )?;
        Ok(Self { job })
    }

    /// Ends the job and waits for its thread (and a check under way). Idempotent.
    pub(crate) fn stop(&self) {
        self.job.stop();
    }
}
