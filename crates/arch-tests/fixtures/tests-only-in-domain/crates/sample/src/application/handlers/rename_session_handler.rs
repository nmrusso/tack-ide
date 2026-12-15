use crate::application::commands::rename_session_command::RenameSessionCommand;

pub struct RenameSessionHandler;

impl RenameSessionHandler {
    pub fn handle(&self, _command: RenameSessionCommand) {}
}

// Offender: inline tests outside the domain; they go in `tests/application/`.
#[cfg(test)]
mod tests {
    use super::*;

    // Offender: a test function, reported on its own.
    #[test]
    fn renames() {
        let _ = RenameSessionHandler;
    }
}
