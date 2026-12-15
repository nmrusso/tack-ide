use std::path::{Path, PathBuf};

/// What a set of catalog folders belongs to: the user's own (`~/.claude`, plugins, `~/.codex`),
/// shared by every session, or one working tree's.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CatalogScope {
    User,
    Project(PathBuf),
}

impl CatalogScope {
    /// The working tree, for a project's scope.
    pub fn root(&self) -> Option<&Path> {
        match self {
            Self::User => None,
            Self::Project(root) => Some(root),
        }
    }
}
