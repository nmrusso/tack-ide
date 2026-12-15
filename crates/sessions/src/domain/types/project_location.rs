use std::path::PathBuf;

/// What a session needs to know about its project to restore it: its name, its root folder,
/// and whether it is open now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectLocation {
    pub name: String,
    pub root: PathBuf,
    pub is_open: bool,
}
