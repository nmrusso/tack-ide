use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::{env, fs};

use ignore::gitignore::Gitignore;
use ignore::{DirEntry, Match, Walk, WalkBuilder};
use shared::{MutexExt, ProcessEnvironment};

use crate::domain::types::listing_options::ListingOptions;
use crate::infrastructure::services::bounded_file::Links;
use crate::infrastructure::services::folder_rules::FolderRules;
use crate::infrastructure::services::git_global_config::GitGlobalConfig;
use crate::infrastructure::services::ignore_file;

/// How the module reads ignore rules, over the `ignore` crate (the engine of ripgrep):
/// `.gitignore` of a folder and every parent, `.ignore`, `.git/info/exclude` and the global git
/// excludes — also outside a git repository. `.git` itself (a folder, or a linked worktree's
/// file) is never walked into nor listed. The global excludes are found through the
/// `ProcessEnvironment` it is given (`GitGlobalConfig`), never the process's own.
///
/// The crate walks and matches but never reads an ignore file: a repository brings them, so they
/// are read here, bounded (`FolderRules`), and one that is not a small regular file is skipped.
pub(crate) struct IgnoreRules {
    global: GitGlobalConfig,
}

const GIT_DIR: &str = ".git";

impl IgnoreRules {
    pub(crate) fn new(environment: Arc<dyn ProcessEnvironment>) -> Self {
        Self {
            global: GitGlobalConfig::new(environment),
        }
    }

    /// The files the global rules come from (they may not exist): the global excludes and the
    /// git config files that can name them.
    pub(crate) fn global_files(&self) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = self.global.excludes_file().into_iter().collect();
        files.extend(self.global.config_files());
        files
    }

    /// A walk of `path` honoring the ignore rules unless `options` asks for ignored entries, and
    /// skipping hidden entries unless it asks for them (one an ignore file re-includes is kept).
    /// Symlinks are not followed.
    pub(crate) fn walk(
        &self,
        path: &Path,
        options: ListingOptions,
        max_depth: Option<usize>,
    ) -> Walk {
        let rules = (!options.show_ignored).then(|| WalkRules::new(self, path));
        WalkBuilder::new(path)
            .standard_filters(false)
            .follow_links(false)
            .max_depth(max_depth)
            .filter_entry(move |entry| {
                if Self::is_git_metadata(entry) {
                    return false;
                }
                match rules
                    .as_ref()
                    .map_or(Match::None, |rules| rules.matched(entry))
                {
                    Match::Ignore(()) => false,
                    Match::Whitelist(()) => true,
                    Match::None => options.show_hidden || !Self::is_hidden(entry),
                }
            })
            .build()
    }

    /// The rules in effect inside `folder`, with the path they are matched at (`folder` with
    /// its symlinks resolved).
    pub(crate) fn inside(&self, folder: &Path) -> (PathBuf, Arc<FolderRules>) {
        let real = fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
        let rules = FolderRules::of(&real, &Arc::new(self.global_rules()));
        (real, rules)
    }

    /// The global excludes. Like the `ignore` crate, an anchored pattern is matched from the
    /// process's working directory. The file is the user's own, so it may be a link.
    fn global_rules(&self) -> Gitignore {
        match (self.global.excludes_file(), env::current_dir()) {
            (Some(file), Ok(from)) => ignore_file::rules(&file, &from, Links::Followed),
            _ => Gitignore::empty(),
        }
    }

    /// The names of the entries directly inside `dir` that the ignore rules do not match
    /// (hidden ones included).
    pub(crate) fn unignored_children(&self, dir: &Path) -> HashSet<OsString> {
        let options = ListingOptions {
            show_hidden: true,
            show_ignored: false,
        };
        self.walk(dir, options, Some(1))
            .filter_map(Result::ok)
            .filter(|entry| entry.depth() == 1)
            .map(|entry| entry.file_name().to_owned())
            .collect()
    }

    /// The folders under `root` (itself included) that a watcher should watch: not ignored, not
    /// `.git`, hidden ones included.
    pub(crate) fn watchable_directories(&self, root: &Path) -> Vec<PathBuf> {
        let options = ListingOptions {
            show_hidden: true,
            show_ignored: false,
        };
        self.walk(root, options, None)
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_some_and(|kind| kind.is_dir()))
            .map(DirEntry::into_path)
            .collect()
    }

    /// A folder that just appeared under a watched tree should be watched too: it is a folder,
    /// not `.git`, and the ignore rules of its parent do not match it.
    pub(crate) fn is_watchable_new_directory(&self, path: &Path) -> bool {
        let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
            return false;
        };
        name != GIT_DIR && path.is_dir() && self.unignored_children(parent).contains(name)
    }

    /// Git's own metadata under the walked folder: the `.git` folder of a repository or the
    /// `.git` file of a linked worktree. Never walked into nor listed.
    fn is_git_metadata(entry: &DirEntry) -> bool {
        entry.depth() > 0 && entry.file_name() == GIT_DIR
    }

    fn is_hidden(entry: &DirEntry) -> bool {
        entry.file_name().as_encoded_bytes().starts_with(b".")
    }
}

/// The ignore rules along one walk. Folders are read as the walk enters them and forgotten as
/// it leaves.
struct WalkRules {
    /// The walked folder as it was given, which every entry's path starts with…
    root: PathBuf,
    /// …and with its symlinks resolved, which the rules are matched at.
    real_root: PathBuf,
    /// Those of the folder the last entry was in.
    current: Mutex<Arc<FolderRules>>,
}

impl WalkRules {
    fn new(rules: &IgnoreRules, root: &Path) -> Self {
        let (real_root, current) = rules.inside(root);
        Self {
            root: root.to_path_buf(),
            real_root,
            current: Mutex::new(current),
        }
    }

    fn matched(&self, entry: &DirEntry) -> Match<()> {
        let Ok(relative) = entry.path().strip_prefix(&self.root) else {
            return Match::None;
        };
        let path = self.real_root.join(relative);
        let Some(folder) = path.parent() else {
            return Match::None;
        };
        let mut current = self.current.lock_unpoisoned();
        *current = current.inside(folder);
        let is_dir = entry.file_type().is_some_and(|kind| kind.is_dir());
        current.matched(&path, is_dir)
    }
}
