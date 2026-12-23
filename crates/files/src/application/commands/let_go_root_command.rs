use std::path::PathBuf;

/// The module that held `root` (`HoldRoot`, the canonical one it answered) needs it no more. Not
/// exposed to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LetGoRootCommand {
    pub root: PathBuf,
}
