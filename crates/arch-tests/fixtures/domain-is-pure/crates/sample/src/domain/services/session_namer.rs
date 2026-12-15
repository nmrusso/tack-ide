// Offender: the domain using the application layer through a relative path.
use super::super::super::application::commands::rename_session_command::RenameSessionCommand;

pub fn name(command: RenameSessionCommand) -> String {
    command.name
}
