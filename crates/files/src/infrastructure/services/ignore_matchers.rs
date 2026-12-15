use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use shared::MutexExt;

use crate::infrastructure::services::folder_rules::FolderRules;
use crate::infrastructure::services::git_exclude;
use crate::infrastructure::services::ignore_rules::IgnoreRules;

/// The per-folder ignore files (`.gitignore`, `.ignore`).
const FOLDER_IGNORE_FILES: [&str; 2] = [".gitignore", ".ignore"];
const GIT_DIR: &str = ".git";
/// Working trees kept at once; past it the cache starts over.
const MAX_WORKING_TREES: usize = 64;

/// What an ignore file looked like: whether it was a link, and when what it leads to was
/// modified and its size; `None` when there was none.
type Stamp = Option<(bool, Option<SystemTime>, u64)>;

/// The ignore rules of one working tree (a folder with `.git`) and the ignore files they were
/// read from.
#[derive(Debug)]
struct TreeRules {
    /// The rules inside each folder looked at so far, by its path from the tree; `None` inside
    /// an ignored folder, where everything is.
    folders: HashMap<PathBuf, Option<Arc<FolderRules>>>,
    /// The tree with its symlinks resolved, which the rules are matched at.
    real_tree: PathBuf,
    /// `info/exclude` and the global excludes (and the git config that names them).
    shared_files: Vec<PathBuf>,
    /// Every ignore file looked at so far, as it was then.
    stamps: HashMap<PathBuf, Stamp>,
}

/// Ignore matchers kept per working tree, so listing many folders of one tree reads and compiles
/// each ignore file once instead of once per folder (in a monorepo that was milliseconds per
/// folder). Before each listing the ignore files that apply to it are checked (one `stat` each:
/// every `.gitignore`/`.ignore` from the folder up to `/`, `info/exclude`, the global excludes and
/// git config); when one changed, appeared or went away the tree's rules are read again. This
/// does not depend on the folder being watched.
///
/// Each tree has its own lock, held while its ignore files are read: reading one tree's never
/// makes another's wait.
pub(crate) struct IgnoreMatchers {
    rules: Arc<IgnoreRules>,
    trees: Mutex<HashMap<PathBuf, Arc<Mutex<Option<TreeRules>>>>>,
}

impl IgnoreMatchers {
    pub(crate) fn new(rules: Arc<IgnoreRules>) -> Self {
        Self {
            rules,
            trees: Mutex::new(HashMap::new()),
        }
    }

    /// For each child of `dir` (its name and whether it is a folder, not a link to one), whether
    /// the ignore rules in effect there match it. `.git` is always ignored.
    pub(crate) fn ignored(&self, dir: &Path, children: &[(&OsStr, bool)]) -> Vec<bool> {
        let tree = working_tree_of(dir);
        let Ok(relative) = dir.strip_prefix(&tree) else {
            return vec![false; children.len()];
        };
        let folder_files = folder_ignore_files(dir);
        let kept = self.kept(&tree);
        let mut kept = kept.lock_unpoisoned();
        let fresh = kept
            .take()
            .filter(|rules| rules.still_valid(&folder_files))
            .unwrap_or_else(|| TreeRules::read(&self.rules, &tree));
        let rules = kept.insert(fresh);
        rules.note(&folder_files);
        let folder_rules = rules.inside(relative);
        let folder = rules.real_tree.join(relative);
        children
            .iter()
            .map(|(name, is_dir)| {
                *name == GIT_DIR
                    || folder_rules
                        .as_ref()
                        .is_none_or(|rules| rules.matched(&folder.join(name), *is_dir).is_ignore())
            })
            .collect()
    }

    /// The place of the rules of the working tree at `tree`, empty until they are read.
    fn kept(&self, tree: &Path) -> Arc<Mutex<Option<TreeRules>>> {
        let mut trees = self.trees.lock_unpoisoned();
        if let Some(kept) = trees.get(tree) {
            return kept.clone();
        }
        if trees.len() >= MAX_WORKING_TREES {
            trees.clear();
        }
        trees.entry(tree.to_path_buf()).or_default().clone()
    }
}

impl TreeRules {
    /// The rules of the working tree at `tree`; the stamps are taken before anything is read, so
    /// an edit made meanwhile is seen next time.
    fn read(rules: &IgnoreRules, tree: &Path) -> Self {
        let mut shared_files = rules.global_files();
        shared_files.extend(git_exclude::of(tree));
        let stamps = shared_files
            .iter()
            .chain(&folder_ignore_files(tree))
            .map(|file| (file.clone(), stamp(file)))
            .collect();
        let (real_tree, root) = rules.inside(tree);
        Self {
            folders: HashMap::from([(PathBuf::new(), Some(root))]),
            real_tree,
            shared_files,
            stamps,
        }
    }

    /// No ignore file looked at so far that applies to a folder (`folder_files`) or to the whole
    /// tree changed since.
    fn still_valid(&self, folder_files: &[PathBuf]) -> bool {
        self.shared_files.iter().chain(folder_files).all(|file| {
            self.stamps
                .get(file)
                .is_none_or(|seen| *seen == stamp(file))
        })
    }

    /// Notes how a folder's ignore files not seen before are now (they are read right after).
    fn note(&mut self, folder_files: &[PathBuf]) {
        for file in folder_files {
            if !self.stamps.contains_key(file) {
                self.stamps.insert(file.clone(), stamp(file));
            }
        }
    }

    /// The rules inside the folder at `relative` from the tree; `None` when it is ignored, or is
    /// inside an ignored folder.
    fn inside(&mut self, relative: &Path) -> Option<Arc<FolderRules>> {
        if let Some(known) = self.folders.get(relative) {
            return known.clone();
        }
        let folder = self.real_tree.join(relative);
        let rules = relative
            .parent()
            .and_then(|parent| self.inside(parent))
            .filter(|parent| !parent.matched(&folder, true).is_ignore())
            .map(|parent| parent.child(&folder));
        self.folders.insert(relative.to_path_buf(), rules.clone());
        rules
    }
}

/// The working tree `dir` is in: the nearest folder (itself included) holding `.git`; `dir`
/// itself outside git.
fn working_tree_of(dir: &Path) -> PathBuf {
    dir.ancestors()
        .find(|folder| fs::symlink_metadata(folder.join(GIT_DIR)).is_ok())
        .unwrap_or(dir)
        .to_path_buf()
}

/// Every `.gitignore` and `.ignore` from `dir` up to `/` (the parents' apply too).
fn folder_ignore_files(dir: &Path) -> Vec<PathBuf> {
    dir.ancestors()
        .flat_map(|folder| FOLDER_IGNORE_FILES.map(|name| folder.join(name)))
        .collect()
}

fn stamp(path: &Path) -> Stamp {
    let own = fs::symlink_metadata(path).ok()?;
    let link = own.is_symlink();
    let metadata = if link { fs::metadata(path).ok()? } else { own };
    Some((link, metadata.modified().ok(), metadata.len()))
}
