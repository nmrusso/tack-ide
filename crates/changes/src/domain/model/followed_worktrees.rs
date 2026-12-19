use std::path::{Path, PathBuf};

/// The worktrees whose changes are followed (watched so the Changes views refresh by
/// themselves): the ones shown most recently, at most `capacity`. Following one more stops
/// following the one shown longest ago.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FollowedWorktrees {
    capacity: usize,
    /// Least recently shown first.
    roots: Vec<PathBuf>,
}

/// What following a worktree changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Following {
    /// It was followed already (now the most recent).
    Already,
    /// It is followed from now on; `evicted` is no longer.
    Started { evicted: Option<PathBuf> },
}

impl FollowedWorktrees {
    /// How many worktrees are followed at once.
    pub const CAPACITY: usize = 8;

    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            roots: Vec::new(),
        }
    }

    /// Follows the worktree at `root` (or marks it shown again).
    pub fn follow(&mut self, root: &Path) -> Following {
        if let Some(at) = self.roots.iter().position(|followed| followed == root) {
            let root = self.roots.remove(at);
            self.roots.push(root);
            return Following::Already;
        }
        self.roots.push(root.to_path_buf());
        let evicted = (self.roots.len() > self.capacity).then(|| self.roots.remove(0));
        Following::Started { evicted }
    }

    /// Whether the worktree at `root` itself is followed (not only one around it).
    pub fn is_followed(&self, root: &Path) -> bool {
        self.roots.iter().any(|followed| followed == root)
    }

    /// Stops following `root` (its watch could not start).
    pub fn forget(&mut self, root: &Path) {
        self.roots.retain(|followed| followed != root);
    }

    /// The followed worktree `path` is in: the deepest (a linked worktree under
    /// `.claude/worktrees/` wins over the main one around it).
    pub fn containing(&self, path: &Path) -> Option<&Path> {
        self.roots
            .iter()
            .filter(|root| shared::is_within(path, root))
            .max_by_key(|root| root.components().count())
            .map(PathBuf::as_path)
    }

    /// Stops following every worktree; returns them.
    pub fn release_all(&mut self) -> Vec<PathBuf> {
        std::mem::take(&mut self.roots)
    }
}

impl Default for FollowedWorktrees {
    fn default() -> Self {
        Self::new(Self::CAPACITY)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn following_again_is_no_new_watch_and_makes_it_the_most_recent() {
        let mut followed = FollowedWorktrees::new(2);
        assert_eq!(
            followed.follow(Path::new("/a")),
            Following::Started { evicted: None }
        );
        followed.follow(Path::new("/b"));
        assert_eq!(followed.follow(Path::new("/a")), Following::Already);
        assert_eq!(
            followed.follow(Path::new("/c")),
            Following::Started {
                evicted: Some(PathBuf::from("/b"))
            }
        );
    }

    #[test]
    fn only_a_followed_root_itself_is_followed() {
        let mut followed = FollowedWorktrees::default();
        followed.follow(Path::new("/app"));
        assert!(followed.is_followed(Path::new("/app")));
        assert!(!followed.is_followed(Path::new("/app/src")));
        assert!(!followed.is_followed(Path::new("/other")));
    }

    #[test]
    fn a_path_belongs_to_the_deepest_followed_worktree() {
        let mut followed = FollowedWorktrees::default();
        followed.follow(Path::new("/app"));
        followed.follow(Path::new("/app/.claude/worktrees/x"));
        assert_eq!(
            followed.containing(Path::new("/app/.claude/worktrees/x/a.rs")),
            Some(Path::new("/app/.claude/worktrees/x"))
        );
        assert_eq!(
            followed.containing(Path::new("/app/src")),
            Some(Path::new("/app"))
        );
        assert_eq!(followed.containing(Path::new("/application")), None);
        followed.forget(Path::new("/app"));
        assert_eq!(followed.containing(Path::new("/app/src")), None);
        assert_eq!(followed.release_all().len(), 1);
    }
}
