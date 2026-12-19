use std::collections::BTreeSet;

use crate::domain::events::files_changed::FilesChanged;

/// What changed in one burst under a folder followed through an `EntryWatcher`, as one
/// subscriber hears it: `/`-separated paths relative to the folder, limited to the folder's own
/// entries (any name) and to what lies under the subscriber's entries. When the watcher lost
/// track (or too much changed), it is `everything` and there are no paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryChanges {
    paths: Vec<String>,
    everything: bool,
}

impl EntryChanges {
    /// The part of `change` a subscriber following `entries` of its root hears; `None` when
    /// nothing of it concerns them. Paths that are not UTF-8 are left out.
    pub(crate) fn of(change: &FilesChanged, entries: &BTreeSet<String>) -> Option<Self> {
        let mut paths = Vec::new();
        for path in &change.paths {
            let Some(relative) = change.root.relative(path) else {
                continue;
            };
            let parts: Option<Vec<&str>> = relative
                .components()
                .map(|component| component.as_os_str().to_str())
                .collect();
            let Some(parts) = parts else {
                continue;
            };
            match parts.as_slice() {
                [] => return Some(Self::everything()),
                [_] => paths.push(parts.join("/")),
                [first, ..] if entries.contains(*first) => paths.push(parts.join("/")),
                _ => {}
            }
        }
        (!paths.is_empty()).then_some(Self {
            paths,
            everything: false,
        })
    }

    fn everything() -> Self {
        Self {
            paths: Vec::new(),
            everything: true,
        }
    }

    pub fn paths(&self) -> &[String] {
        &self.paths
    }

    /// Anything under the folder may have changed: read everything again.
    pub fn is_everything(&self) -> bool {
        self.everything
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::domain::model::file_root::FileRoot;

    fn change(paths: &[&str]) -> FilesChanged {
        FilesChanged {
            root: FileRoot::new("/r").expect("absolute"),
            paths: paths.iter().map(PathBuf::from).collect(),
        }
    }

    fn entries(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn keeps_the_roots_own_entries_and_what_is_under_the_subscribers() {
        let heard = EntryChanges::of(
            &change(&["/r/README.md", "/r/notes/a.md", "/r/other/b.md", "/r/notes"]),
            &entries(&["notes"]),
        )
        .expect("heard");

        assert_eq!(heard.paths(), ["README.md", "notes/a.md", "notes"]);
        assert!(!heard.is_everything());
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn nothing_of_the_subscribers_is_nothing_to_hear() {
        assert_eq!(
            EntryChanges::of(&change(&["/r/other/b.md"]), &entries(&["notes"])),
            None
        );
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn the_root_itself_is_everything() {
        let heard = EntryChanges::of(&change(&["/r"]), &entries(&["notes"])).expect("heard");

        assert!(heard.is_everything());
        assert!(heard.paths().is_empty());
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn paths_outside_the_root_are_left_out() {
        assert_eq!(
            EntryChanges::of(&change(&["/elsewhere/notes/a.md"]), &entries(&["notes"])),
            None
        );
    }
}
