use std::cmp::Ordering;
use std::path::PathBuf;

use crate::domain::types::entry_kind::EntryKind;
use crate::domain::types::listing_options::ListingOptions;

/// One entry of a folder as listed: a file or a folder (possibly through a symlink), and whether
/// the ignore rules (`.gitignore`…) match it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryEntry {
    pub name: String,
    pub path: PathBuf,
    pub kind: EntryKind,
    pub symlink: bool,
    pub ignored: bool,
    pub size: u64,
}

impl DirectoryEntry {
    /// Dot-files and dot-folders.
    pub fn is_hidden(&self) -> bool {
        self.name.starts_with('.')
    }

    pub fn is_ignored(&self) -> bool {
        self.ignored
    }

    pub fn is_directory(&self) -> bool {
        self.kind == EntryKind::Directory
    }

    /// Git's own metadata: the `.git` folder of a repository, or the `.git` file of a linked
    /// worktree (it points at the repository).
    pub fn is_git_metadata(&self) -> bool {
        self.name == ".git"
    }

    /// The entry is shown under `options`: hidden and ignored entries only when asked for, git's
    /// own metadata never.
    pub fn is_visible_with(&self, options: ListingOptions) -> bool {
        !self.is_git_metadata()
            && (options.show_hidden || !self.is_hidden())
            && (options.show_ignored || !self.is_ignored())
    }

    /// Tree order: folders first, then by name ignoring case (ties by exact name).
    pub fn tree_order(&self, other: &Self) -> Ordering {
        other
            .is_directory()
            .cmp(&self.is_directory())
            .then_with(|| self.name.to_lowercase().cmp(&other.name.to_lowercase()))
            .then_with(|| self.name.cmp(&other.name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, kind: EntryKind, ignored: bool) -> DirectoryEntry {
        DirectoryEntry {
            name: name.to_owned(),
            path: PathBuf::from("/r").join(name),
            kind,
            symlink: false,
            ignored,
            size: 0,
        }
    }

    #[test]
    fn hidden_and_ignored_entries_are_shown_only_when_asked() {
        let hidden = entry(".env", EntryKind::File, false);
        let ignored = entry("target", EntryKind::Directory, true);
        let plain = entry("src", EntryKind::Directory, false);
        let default = ListingOptions::default();
        assert!(plain.is_visible_with(default));
        assert!(!hidden.is_visible_with(default));
        assert!(!ignored.is_visible_with(default));
        let all = ListingOptions {
            show_hidden: true,
            show_ignored: true,
        };
        assert!(hidden.is_visible_with(all));
        assert!(ignored.is_visible_with(all));
    }

    #[test]
    fn git_metadata_is_never_shown_folder_or_file() {
        let all = ListingOptions {
            show_hidden: true,
            show_ignored: true,
        };
        let folder = entry(".git", EntryKind::Directory, false);
        // A linked worktree's `.git` is a file.
        let file = entry(".git", EntryKind::File, false);
        assert!(folder.is_git_metadata() && file.is_git_metadata());
        assert!(!folder.is_visible_with(all));
        assert!(!file.is_visible_with(all));
        assert!(entry(".github", EntryKind::Directory, false).is_visible_with(all));
        assert!(entry(".gitignore", EntryKind::File, false).is_visible_with(all));
    }

    #[test]
    fn folders_come_first_then_names_ignoring_case() {
        let mut entries = [
            entry("b.rs", EntryKind::File, false),
            entry("Zeta", EntryKind::Directory, false),
            entry("A.rs", EntryKind::File, false),
            entry("alpha", EntryKind::Directory, false),
        ];
        entries.sort_by(DirectoryEntry::tree_order);
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["alpha", "Zeta", "A.rs", "b.rs"]);
    }
}
