use std::sync::Arc;

use crate::application::commands::rename_session_command::RenameSessionCommand;
use crate::application::services::rename_policy;
use crate::domain::repositories::session_repository::SessionRepository;

pub struct RenameSessionHandler {
    repository: Arc<dyn SessionRepository>,
}

impl RenameSessionHandler {
    pub fn new(repository: Arc<dyn SessionRepository>) -> Self {
        Self { repository }
    }

    pub async fn handle(&self, command: RenameSessionCommand) -> Result<(), String> {
        let _ = (&self.repository, command, rename_policy::allowed);
        Ok(())
    }
}
