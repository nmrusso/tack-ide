use std::path::PathBuf;

use sessions::SessionId;

/// The documents of a session changed: list them again.
///
/// `added` are the ones it did not have that its agents wrote or named, the most recent first
/// (what a count of new documents adds). Empty when only their order or what is on disk changed,
/// when the user pointed at a file in the terminal, and when the session is gone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentsChanged {
    pub session_id: SessionId,
    pub added: Vec<PathBuf>,
}
