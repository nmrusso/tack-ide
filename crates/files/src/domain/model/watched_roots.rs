use std::collections::HashMap;

use crate::domain::model::file_root::FileRoot;

/// Who is watching which root. Several views may watch the same root; the watcher starts with
/// the first and stops with the last.
#[derive(Debug, Default)]
pub struct WatchedRoots {
    watchers: HashMap<FileRoot, usize>,
}

impl WatchedRoots {
    /// Counts one more watcher of `root`; `true` when it is the first (start watching).
    pub fn acquire(&mut self, root: &FileRoot) -> bool {
        let count = self.watchers.entry(root.clone()).or_insert(0);
        *count += 1;
        *count == 1
    }

    /// Counts one watcher less; `true` when it was the last (stop watching). Releasing a root
    /// nobody watches does nothing.
    pub fn release(&mut self, root: &FileRoot) -> bool {
        match self.watchers.get_mut(root) {
            Some(count) if *count > 1 => {
                *count -= 1;
                false
            }
            Some(_) => {
                self.watchers.remove(root);
                true
            }
            None => false,
        }
    }

    /// Forgets every watched root, whoever watched it; returns them (to stop watching each).
    pub fn release_all(&mut self) -> Vec<FileRoot> {
        self.watchers.drain().map(|(root, _)| root).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> FileRoot {
        FileRoot::new("/r").expect("absolute")
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn the_first_acquire_starts_and_the_last_release_stops() {
        let mut roots = WatchedRoots::default();
        assert!(roots.acquire(&root()));
        assert!(!roots.acquire(&root()));
        assert!(!roots.release(&root()));
        assert!(roots.release(&root()));
        // Gone: the next acquire starts again.
        assert!(roots.acquire(&root()));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn releasing_an_unwatched_root_does_nothing() {
        let mut roots = WatchedRoots::default();
        assert!(!roots.release(&root()));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn releasing_all_returns_each_root_once_and_forgets_them() {
        let mut roots = WatchedRoots::default();
        let other = FileRoot::new("/s").expect("absolute");
        roots.acquire(&root());
        roots.acquire(&root());
        roots.acquire(&other);

        let mut released = roots.release_all();
        released.sort_by(|a, b| a.as_path().cmp(b.as_path()));

        assert_eq!(released, vec![root(), other]);
        assert!(roots.release_all().is_empty());
        assert!(roots.acquire(&root()), "watching starts again");
    }
}
