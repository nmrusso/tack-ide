use std::path::PathBuf;

/// Follow the changes under `root` for another module until it lets it go (`LetGoRoot`), whatever
/// the page watches or releases. Not exposed to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoldRootCommand {
    pub root: PathBuf,
}
