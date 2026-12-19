use std::path::{Path, PathBuf};

use crate::domain::types::git_location::GitLocation;

/// A worktree to read and the folder it is read for. Git runs at `root`, but the user trusts
/// folders, and the one opened may be inside it (a project that is a folder of its repository):
/// the read has that folder's trust. It says nothing about the trust of `root` itself, so it is
/// made again for each request, from the folder the request names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedWorktree {
    root: PathBuf,
    opened: Option<Opened>,
}

/// What was opened to reach a worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Opened {
    /// The folder in the worktree; `None` when only another worktree was opened.
    folder: Option<PathBuf>,
    /// A folder opened in another worktree of the repository, read in the same answer.
    beside: Option<PathBuf>,
    /// The repository those folders are in.
    repository: PathBuf,
}

impl OpenedWorktree {
    /// `root`, opened itself: only its own trust counts.
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            opened: None,
        }
    }

    /// The worktree `folder` is in, which is at `location`.
    pub fn of(folder: impl Into<PathBuf>, location: &GitLocation) -> Self {
        Self {
            root: location.root.clone(),
            opened: Some(Opened {
                folder: Some(folder.into()),
                beside: None,
                repository: location.repository.clone(),
            }),
        }
    }

    /// The worktree at `root` of the same repository, read in the answer about this one.
    #[must_use]
    pub fn sibling(&self, root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        if root == self.root {
            return self.clone();
        }
        Self {
            root,
            opened: self.opened.as_ref().map(|opened| Opened {
                folder: None,
                beside: opened.folder.clone(),
                repository: opened.repository.clone(),
            }),
        }
    }

    /// This worktree, read together with `other` of the same repository.
    #[must_use]
    pub fn read_with(mut self, other: &Self) -> Self {
        if let (Some(opened), Some(other)) = (&mut self.opened, &other.opened) {
            opened.beside.clone_from(&other.folder);
        }
        self
    }

    /// Where git runs, and what paths are relative to.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The folder opened in this worktree, when it is not its root.
    pub fn folder_inside(&self) -> Option<&Path> {
        self.opened
            .as_ref()
            .and_then(|opened| opened.folder.as_deref())
            .filter(|folder| *folder != self.root)
    }

    /// The folder opened in another worktree of the repository.
    pub fn folder_beside(&self) -> Option<&Path> {
        self.opened
            .as_ref()
            .and_then(|opened| opened.beside.as_deref())
    }

    /// Whether `repository` is the one the opened folders are in.
    pub fn is_of_repository(&self, repository: &Path) -> bool {
        self.opened
            .as_ref()
            .is_some_and(|opened| shared::is_same_path(&opened.repository, repository))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn location(root: &str) -> GitLocation {
        GitLocation {
            root: PathBuf::from(root),
            repository: PathBuf::from("/repo/.git"),
        }
    }

    #[test]
    fn it_tells_the_folder_opened_inside_it_from_its_root() {
        let api = OpenedWorktree::of("/repo/api", &location("/repo"));
        assert_eq!(api.root(), Path::new("/repo"));
        assert_eq!(api.folder_inside(), Some(Path::new("/repo/api")));
        assert_eq!(api.folder_beside(), None);

        let whole = OpenedWorktree::of("/repo", &location("/repo"));
        assert_eq!(whole.folder_inside(), None);
        let alone = OpenedWorktree::at("/repo");
        assert_eq!((alone.folder_inside(), alone.folder_beside()), (None, None));
        assert!(!alone.is_of_repository(Path::new("/repo/.git")));
    }

    #[test]
    fn another_worktree_is_read_for_the_folder_that_was_opened() {
        let api = OpenedWorktree::of("/repo/api", &location("/repo"));

        let linked = api.sibling("/linked");

        assert_eq!(linked.root(), Path::new("/linked"));
        assert_eq!(linked.folder_inside(), None);
        assert_eq!(linked.folder_beside(), Some(Path::new("/repo/api")));
        assert!(linked.is_of_repository(Path::new("/repo/.git")));
        assert!(!linked.is_of_repository(Path::new("/else/.git")));
        assert_eq!(api.sibling("/repo"), api, "its own worktree is itself");
    }

    #[test]
    fn two_worktrees_read_together_know_each_others_folder() {
        let left = OpenedWorktree::of("/repo/api", &location("/repo"));
        let right = OpenedWorktree::of("/linked", &location("/linked"));

        let read = right.clone().read_with(&left);

        assert_eq!(read.root(), Path::new("/linked"));
        assert_eq!(read.folder_beside(), Some(Path::new("/repo/api")));
        assert_eq!(
            left.read_with(&right).folder_beside(),
            Some(Path::new("/linked"))
        );
    }
}
