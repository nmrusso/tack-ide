use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::stop_all_language_servers_command::StopAllLanguageServersCommand;
use crate::application::services::language_server_starts::LanguageServerStarts;
use crate::application::services::language_server_stopper::LanguageServerStopper;

/// Stops every server and blocks until their processes are gone (the app is about to exit),
/// after the starts in flight end. No server starts after it (opens are refused with
/// `ShuttingDown`); a second call finds nothing left.
pub struct StopAllLanguageServersHandler {
    stopper: Arc<LanguageServerStopper>,
    lifecycle: Arc<Mutex<()>>,
    starts: Arc<LanguageServerStarts>,
}

impl StopAllLanguageServersHandler {
    pub(crate) fn new(
        stopper: Arc<LanguageServerStopper>,
        lifecycle: Arc<Mutex<()>>,
        starts: Arc<LanguageServerStarts>,
    ) -> Self {
        Self {
            stopper,
            lifecycle,
            starts,
        }
    }

    /// Returns how many server processes were ended.
    pub fn handle(&self, _command: StopAllLanguageServersCommand) -> usize {
        // Closed under the lifecycle lock, where opens take their turns: no start begins after
        // this, so none can slip in between the wait and the stop.
        {
            let _lifecycle = self.lifecycle.lock_unpoisoned();
            self.starts.close();
        }
        // A server being started is registered once its start ends (under the lock, which is
        // why it is not held here): wait for it, or it would outlive the app.
        self.starts.wait_until_idle();
        let _lifecycle = self.lifecycle.lock_unpoisoned();
        let stopped = self.stopper.stop_all();
        tracing::info!(stopped, "all language servers stopped");
        stopped
    }
}
