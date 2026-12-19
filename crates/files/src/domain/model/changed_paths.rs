use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::domain::events::files_changed::FilesChanged;
use crate::domain::model::file_root::FileRoot;
use crate::domain::types::file_limits::MAX_CHANGED_PATHS;

/// The paths that changed under a root during one burst, deduplicated, until they are reported
/// as one `FilesChanged`. Too many paths, or a watcher that lost track, collapse to "the root".
#[derive(Debug, Clone)]
pub struct ChangedPaths {
    root: FileRoot,
    paths: BTreeSet<PathBuf>,
    everything: bool,
}

impl ChangedPaths {
    pub fn new(root: FileRoot) -> Self {
        Self {
            root,
            paths: BTreeSet::new(),
            everything: false,
        }
    }

    /// Records a change of `path`. Paths outside the root and inside `.git` are not the tree's
    /// business and are dropped.
    pub fn add(&mut self, path: &Path) {
        if self.everything || !self.root.contains(path) || self.is_in_git_dir(path) {
            return;
        }
        self.paths.insert(path.to_path_buf());
        if self.paths.len() > MAX_CHANGED_PATHS {
            self.mark_everything();
        }
    }

    /// The watcher lost events: everything must be refreshed.
    pub fn mark_everything(&mut self) {
        self.everything = true;
        self.paths.clear();
    }

    pub fn is_empty(&self) -> bool {
        !self.everything && self.paths.is_empty()
    }

    /// The event to publish, or `None` when nothing relevant changed.
    pub fn take(&mut self) -> Option<FilesChanged> {
        if self.is_empty() {
            return None;
        }
        let paths = if self.everything {
            vec![self.root.as_path().to_path_buf()]
        } else {
            std::mem::take(&mut self.paths).into_iter().collect()
        };
        self.everything = false;
        Some(FilesChanged {
            root: self.root.clone(),
            paths,
        })
    }

    fn is_in_git_dir(&self, path: &Path) -> bool {
        self.root
            .relative(path)
            .is_some_and(|relative| relative.components().any(|c| c.as_os_str() == ".git"))
    }
}

#[cfg(test)]
mod tests {
    use test_support::{abs, abs_path};

    use super::*;

    fn changes() -> ChangedPaths {
        ChangedPaths::new(FileRoot::new(abs("/r")).expect("absolute"))
    }

    #[test]
    fn nothing_recorded_is_nothing_to_report() {
        assert!(changes().take().is_none());
    }

    #[test]
    fn reports_each_path_once_in_order_then_starts_over() {
        let mut changes = changes();
        changes.add(&abs_path("/r/b"));
        changes.add(&abs_path("/r/a"));
        changes.add(&abs_path("/r/b"));
        let event = changes.take().expect("an event");
        assert_eq!(event.paths, [abs_path("/r/a"), abs_path("/r/b")]);
        assert!(changes.take().is_none());
    }

    #[test]
    fn drops_paths_outside_the_root_and_inside_git() {
        let mut changes = changes();
        changes.add(&abs_path("/elsewhere/a"));
        changes.add(&abs_path("/r/.git/index"));
        changes.add(&abs_path("/r/sub/.git/HEAD"));
        assert!(changes.take().is_none());
    }

    #[test]
    fn too_many_paths_collapse_to_the_root() {
        let mut changes = changes();
        for index in 0..=MAX_CHANGED_PATHS {
            changes.add(&abs_path(&format!("/r/{index}")));
        }
        let event = changes.take().expect("an event");
        assert_eq!(event.paths, [abs_path("/r")]);
    }

    #[test]
    fn a_lost_track_reports_the_root() {
        let mut changes = changes();
        changes.add(&abs_path("/r/a"));
        changes.mark_everything();
        changes.add(&abs_path("/r/b"));
        assert_eq!(changes.take().expect("event").paths, [abs_path("/r")]);
    }
}
