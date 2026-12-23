use std::collections::HashMap;

use crate::domain::model::file_root::FileRoot;

/// Who is watching which root: the page's views and other modules. The watcher starts with the
/// first and stops with the last, whoever they are.
#[derive(Debug, Default)]
pub struct WatchedRoots {
    watchers: HashMap<FileRoot, Watchers>,
}

/// How many follow one root.
#[derive(Debug, Default)]
struct Watchers {
    /// Views of the page: gone with it when it reloads.
    page: usize,
    /// Other modules: until each lets it go.
    modules: usize,
}

impl Watchers {
    fn total(&self) -> usize {
        self.page + self.modules
    }
}

impl WatchedRoots {
    /// Counts one more watcher of `root` in the page; `true` when it is the first of all (start
    /// watching).
    pub fn acquire(&mut self, root: &FileRoot) -> bool {
        self.add(root, |watchers| &mut watchers.page)
    }

    /// Counts one watcher of the page less; `true` when it was the last of all (stop watching).
    /// Releasing a root the page does not watch does nothing.
    pub fn release(&mut self, root: &FileRoot) -> bool {
        self.take(root, |watchers| &mut watchers.page)
    }

    /// Counts one more module following `root`; `true` when it is the first of all.
    pub fn hold(&mut self, root: &FileRoot) -> bool {
        self.add(root, |watchers| &mut watchers.modules)
    }

    /// Counts one module less; `true` when it was the last of all. Letting go of a root no module
    /// holds does nothing.
    pub fn let_go(&mut self, root: &FileRoot) -> bool {
        self.take(root, |watchers| &mut watchers.modules)
    }

    /// Forgets every watcher of the page; returns the roots nobody follows any more (to stop
    /// watching each).
    pub fn release_all(&mut self) -> Vec<FileRoot> {
        let mut released = Vec::new();
        self.watchers.retain(|root, watchers| {
            watchers.page = 0;
            let followed = watchers.total() > 0;
            if !followed {
                released.push(root.clone());
            }
            followed
        });
        released
    }

    fn add(&mut self, root: &FileRoot, side: fn(&mut Watchers) -> &mut usize) -> bool {
        let watchers = self.watchers.entry(root.clone()).or_default();
        *side(watchers) += 1;
        watchers.total() == 1
    }

    fn take(&mut self, root: &FileRoot, side: fn(&mut Watchers) -> &mut usize) -> bool {
        let Some(watchers) = self.watchers.get_mut(root) else {
            return false;
        };
        let count = side(watchers);
        if *count == 0 {
            return false;
        }
        *count -= 1;
        let last = watchers.total() == 0;
        if last {
            self.watchers.remove(root);
        }
        last
    }
}

#[cfg(test)]
mod tests {
    use test_support::abs;

    use super::*;

    fn root() -> FileRoot {
        FileRoot::new(abs("/r")).expect("absolute")
    }

    #[test]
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
    fn releasing_an_unwatched_root_does_nothing() {
        let mut roots = WatchedRoots::default();
        assert!(!roots.release(&root()));
    }

    #[test]
    fn releasing_all_returns_each_root_once_and_forgets_them() {
        let mut roots = WatchedRoots::default();
        let other = FileRoot::new(abs("/s")).expect("absolute");
        roots.acquire(&root());
        roots.acquire(&root());
        roots.acquire(&other);

        let mut released = roots.release_all();
        released.sort_by(|a, b| a.as_path().cmp(b.as_path()));

        assert_eq!(released, vec![root(), other]);
        assert!(roots.release_all().is_empty());
        assert!(roots.acquire(&root()), "watching starts again");
    }

    #[test]
    fn a_root_a_module_holds_outlives_the_page() {
        let mut roots = WatchedRoots::default();
        assert!(roots.hold(&root()));
        assert!(!roots.acquire(&root()), "watched already");

        assert!(roots.release_all().is_empty(), "a module still follows it");
        assert!(!roots.release(&root()), "not the page's any more");
        assert!(roots.let_go(&root()));
        assert!(!roots.let_go(&root()));
    }

    #[test]
    fn a_root_the_page_watches_outlives_the_module() {
        let mut roots = WatchedRoots::default();
        roots.acquire(&root());
        assert!(!roots.hold(&root()));
        assert!(!roots.let_go(&root()));
        assert!(roots.release(&root()));
    }
}
