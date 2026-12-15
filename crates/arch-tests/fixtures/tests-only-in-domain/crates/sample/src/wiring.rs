use crate::application::handlers::rename_session_handler::RenameSessionHandler;

pub struct Handlers {
    pub(crate) rename_session: RenameSessionHandler,
}

// Offender: a test-only module in wiring (`all` still requires `test`).
#[cfg(all(test, unix))]
mod checks {}
