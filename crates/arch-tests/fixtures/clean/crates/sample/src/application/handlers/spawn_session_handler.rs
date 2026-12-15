use super::super::commands::rename_session_command::RenameSessionCommand;

pub struct SpawnSessionHandler;

impl SpawnSessionHandler {
    pub async fn handle(&self, _command: RenameSessionCommand) -> Result<(), String> {
        Ok(())
    }
}
