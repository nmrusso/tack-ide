use std::path::{Path, PathBuf};
use std::sync::Arc;

use ignore::Match;
use ignore::gitignore::Gitignore;

use crate::infrastructure::services::bounded_file::Links;
use crate::infrastructure::services::{git_exclude, ignore_file};

/// The ignore rules in effect inside one folder: those of its own ignore files, over its
/// parents' up to `/`, over the global excludes. Read once, when built.
///
/// Precedence, as the `ignore` crate has it: `.ignore`, then `.gitignore`, then `info/exclude`
/// (of whichever folder holds a `.git`), then the global excludes; in each, the nearest
/// folder's. A nested repository has its parents' rules too.
#[derive(Debug)]
pub(crate) struct FolderRules {
    folder: PathBuf,
    /// Its `.ignore`, `.gitignore` and `info/exclude`, most important first.
    own: [Gitignore; 3],
    parent: Option<Arc<Self>>,
    global: Arc<Gitignore>,
}

impl FolderRules {
    /// The rules in effect inside `folder` (absolute, symlinks resolved).
    pub(crate) fn of(folder: &Path, global: &Arc<Gitignore>) -> Arc<Self> {
        let parent = folder.parent().map(|parent| Self::of(parent, global));
        Self::read(folder, parent, global.clone())
    }

    /// The rules in effect inside `folder`, a folder directly in this one.
    pub(crate) fn child(self: &Arc<Self>, folder: &Path) -> Arc<Self> {
        Self::read(folder, Some(self.clone()), self.global.clone())
    }

    /// The rules in effect inside `folder`, anywhere in the same filesystem: only the folders
    /// not above this one are read.
    pub(crate) fn inside(self: &Arc<Self>, folder: &Path) -> Arc<Self> {
        if self.folder == folder {
            return self.clone();
        }
        match (&self.parent, folder.parent()) {
            (_, Some(parent)) if parent.starts_with(&self.folder) => {
                self.inside(parent).child(folder)
            }
            (Some(above), _) => above.inside(folder),
            _ => self.clone(),
        }
    }

    /// What the rules say of `path`, an entry of this folder.
    pub(crate) fn matched(&self, path: &Path, is_dir: bool) -> Match<()> {
        let matched = |rules: &Gitignore| match rules.matched(path, is_dir) {
            Match::None => None,
            found => Some(found.map(|_| ())),
        };
        (0..self.own.len())
            .find_map(|file| {
                self.up_to_the_top()
                    .find_map(|folder| matched(&folder.own[file]))
            })
            .or_else(|| matched(&self.global))
            .unwrap_or(Match::None)
    }

    fn up_to_the_top(&self) -> impl Iterator<Item = &Self> {
        std::iter::successors(Some(self), |rules| rules.parent.as_deref())
    }

    fn read(folder: &Path, parent: Option<Arc<Self>>, global: Arc<Gitignore>) -> Arc<Self> {
        let rules = |file: PathBuf| ignore_file::rules(&file, folder, Links::Refused);
        Arc::new(Self {
            folder: folder.to_path_buf(),
            own: [
                rules(folder.join(".ignore")),
                rules(folder.join(".gitignore")),
                git_exclude::of(folder).map_or_else(Gitignore::empty, rules),
            ],
            parent,
            global,
        })
    }
}
