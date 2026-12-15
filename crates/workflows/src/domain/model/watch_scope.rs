use std::collections::BTreeSet;

use crate::domain::types::profile_file::{PROFILE_FILES, profile_dir};

/// What to watch in a working tree so the panel follows its artifacts: the top-level entries
/// (folders or files) that hold them, plus, when a glob starts at the root, every root entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WatchScope {
    entries: BTreeSet<String>,
    any_root_entry: bool,
}

impl WatchScope {
    /// Only the profile's own folders, the current and the legacy one (a project without a
    /// usable profile).
    pub(crate) fn profile_only() -> Self {
        let mut scope = Self::default();
        for file in PROFILE_FILES {
            scope.include(profile_dir(file));
        }
        scope
    }

    /// A project without a usable profile: the profile's folders and the top-level folders of
    /// the conventions the app detects, so creating either is noticed.
    pub(crate) fn unconfigured<'a>(detected_in: impl IntoIterator<Item = &'a str>) -> Self {
        let mut scope = Self::profile_only();
        for dir in detected_in {
            scope.include(dir.split('/').next().unwrap_or(dir));
        }
        scope
    }

    pub(crate) fn include(&mut self, entry: &str) {
        self.entries.insert(entry.to_owned());
    }

    pub(crate) fn include_any_root_entry(&mut self) {
        self.any_root_entry = true;
    }

    /// The top-level entries to watch (recursively when they are folders).
    pub fn entries(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(String::as_str)
    }

    /// Whether a change at `path` (relative to the root) may concern an artifact.
    pub fn covers(&self, path: &str) -> bool {
        match path.split_once('/') {
            Some((first, _)) => self.entries.contains(first),
            None => self.any_root_entry || self.entries.contains(path),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_paths_under_its_entries() {
        let mut scope = WatchScope::default();
        scope.include(".CHANGELOG");
        assert!(scope.covers(".CHANGELOG"));
        assert!(scope.covers(".CHANGELOG/A-1/PLAN.md"));
        assert!(!scope.covers("src/main.rs"));
        assert!(!scope.covers(".CHANGELOGS/x"));
        assert!(!scope.covers("README.md"));
    }

    #[test]
    fn any_root_entry_covers_root_files_only() {
        let mut scope = WatchScope::default();
        scope.include_any_root_entry();
        assert!(scope.covers("README.md"));
        assert!(!scope.covers("src/main.rs"));
    }

    #[test]
    fn the_profile_folders_new_and_legacy_are_both_followed() {
        let scope = WatchScope::profile_only();
        assert_eq!(
            scope.entries().collect::<Vec<_>>(),
            vec![".aiside", ".tack"]
        );
        assert!(scope.covers(".tack/workflow.toml"));
        assert!(scope.covers(".aiside/workflow.toml"));
    }

    #[test]
    fn unconfigured_follows_the_profile_and_the_detected_folders() {
        let scope = WatchScope::unconfigured(["specs", ".kiro/specs"]);
        assert_eq!(
            scope.entries().collect::<Vec<_>>(),
            vec![".aiside", ".kiro", ".tack", "specs"]
        );
    }

    #[test]
    fn lists_its_entries_once() {
        let mut scope = WatchScope::default();
        scope.include(".tack");
        scope.include(".CHANGELOG");
        scope.include(".tack");
        assert_eq!(
            scope.entries().collect::<Vec<_>>(),
            vec![".CHANGELOG", ".tack"]
        );
    }
}
