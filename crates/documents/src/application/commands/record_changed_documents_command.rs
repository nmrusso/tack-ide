use std::path::PathBuf;

/// Files changed under a watched root: the documents among them belong to the Codex sessions
/// working there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordChangedDocumentsCommand {
    pub root: PathBuf,
    pub paths: Vec<PathBuf>,
}
