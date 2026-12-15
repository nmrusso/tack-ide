// Offender: an event handler loading from a repository instead of dispatching a command.
use crate::domain::repositories::session_repository::SessionRepository;

pub fn on_terminal_exited(_repository: &dyn SessionRepository) {}
