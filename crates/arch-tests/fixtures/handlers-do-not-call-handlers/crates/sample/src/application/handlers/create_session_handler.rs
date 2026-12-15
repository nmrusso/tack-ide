// Offender: a handler calling another handler through a sibling path.
use super::rename_session_handler::RenameSessionHandler;

pub struct CreateSessionHandler {
    pub rename: RenameSessionHandler,
}
