use std::sync::{Arc, Mutex, PoisonError};

use crate::application::commands::stop_language_server_command::StopLanguageServerCommand;
use crate::application::services::language_server_stopper::LanguageServerStopper;
use crate::domain::model::language_server::LanguageServerId;
use crate::domain::types::language_error::LanguageError;

/// Stops one server: `shutdown` + `exit`, then its process group is ended in the background.
pub struct StopLanguageServerHandler {
    stopper: Arc<LanguageServerStopper>,
    lifecycle: Arc<Mutex<()>>,
}

impl StopLanguageServerHandler {
    pub(crate) fn new(stopper: Arc<LanguageServerStopper>, lifecycle: Arc<Mutex<()>>) -> Self {
        Self { stopper, lifecycle }
    }

    pub fn handle(&self, command: StopLanguageServerCommand) -> Result<(), LanguageError> {
        let id = LanguageServerId::parse(&command.server_id)
            .map_err(|_| LanguageError::InvalidId(command.server_id.clone()))?;
        let _lifecycle = self
            .lifecycle
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        self.stopper.stop(id)
    }
}
