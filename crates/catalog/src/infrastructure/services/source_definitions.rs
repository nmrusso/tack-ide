use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};

use files::{DirectoryEntry, FileSystem, FilesError};

use crate::domain::types::catalog_file::CatalogFile;
use crate::domain::types::catalog_item_kind::CatalogItemKind;
use crate::domain::types::catalog_source::CatalogSource;

/// Definitions listed of one source at most.
const MAX_DEFINITIONS: usize = 2_000;
/// Folders listed at most to find one kind of definition of a source (a link may lead to a
/// large tree).
const MAX_FOLDERS: usize = 2_000;

/// The definitions of one source, gathered from its folders (all inside its home folder).
///
/// Symlinked folders and files are followed, wherever they lead: users link skills from
/// elsewhere. Links may also lead back to where they are, so each real folder is listed once
/// and each real file is one definition, under its own path rather than a link's when it has one
/// in the source; and no more than `MAX_DEFINITIONS` are kept.
pub(crate) struct SourceDefinitions<'a> {
    files: &'a dyn FileSystem,
    source: CatalogSource,
    home: PathBuf,
    /// `home` with its symlinks resolved.
    real_home: PathBuf,
    found: Vec<Definition>,
}

/// A definition found.
struct Definition {
    file: CatalogFile,
    /// Its path with every symlink resolved.
    real: PathBuf,
    /// Its path goes through a link (other than to the source's home).
    linked: bool,
}

impl<'a> SourceDefinitions<'a> {
    pub(crate) fn new(files: &'a dyn FileSystem, source: CatalogSource, home: &Path) -> Self {
        Self {
            files,
            source,
            home: home.to_path_buf(),
            real_home: files
                .canonicalize(home)
                .unwrap_or_else(|_| home.to_path_buf()),
            found: Vec::new(),
        }
    }

    /// `<folder>/<name>/SKILL.md` for every visible folder of `folder`.
    pub(crate) fn skills(&mut self, folder: &str) {
        for entry in self.visible_entries(&self.home.join(folder)) {
            if entry.is_directory() {
                self.file(
                    CatalogItemKind::Skill,
                    entry.path.join("SKILL.md"),
                    entry.name,
                );
            }
        }
    }

    /// The `.md` files under `folder`, at most `depth` levels down (1: directly in it), named by
    /// their file stem.
    pub(crate) fn markdown_files(&mut self, kind: CatalogItemKind, folder: &str, depth: usize) {
        for path in self.markdown_under(&self.home.join(folder), depth) {
            if let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) {
                let name = stem.to_owned();
                self.file(kind, path, name);
            }
        }
    }

    /// The definition at `path`, when a file is there (through a link or not).
    pub(crate) fn file(&mut self, kind: CatalogItemKind, path: PathBuf, default_name: String) {
        let is_file = matches!(
            self.files.entry_metadata(&path),
            Ok(Some(metadata)) if !metadata.is_directory()
        );
        // Not a broken link either.
        let Some(real) = is_file
            .then(|| self.files.canonicalize(&path).ok())
            .flatten()
        else {
            return;
        };
        let own = path
            .strip_prefix(&self.home)
            .map(|relative| self.real_home.join(relative));
        self.found.push(Definition {
            linked: own.as_ref() != Ok(&real),
            real,
            file: CatalogFile {
                kind,
                source: self.source.clone(),
                path,
                default_name,
            },
        });
    }

    /// What was gathered: each real file once, up to the cap.
    pub(crate) fn into_files(self) -> Vec<CatalogFile> {
        let mut found = self.found;
        found.sort_by_key(|definition| definition.linked);
        let mut seen = HashSet::new();
        found.retain(|definition| seen.insert(definition.real.clone()));
        if found.len() > MAX_DEFINITIONS {
            tracing::warn!(
                home = %self.home.display(),
                found = found.len(),
                kept = MAX_DEFINITIONS,
                "too many catalog definitions"
            );
            found.truncate(MAX_DEFINITIONS);
        }
        found
            .into_iter()
            .map(|definition| definition.file)
            .collect()
    }

    /// The folders that are no links are listed first, so a folder is not reached through a link
    /// while it can be reached by its own path.
    fn markdown_under(&self, dir: &Path, depth: usize) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut listed = HashSet::new();
        let mut folders = vec![(dir.to_path_buf(), 1)];
        let mut links = VecDeque::new();
        while let Some((folder, level)) = folders.pop().or_else(|| links.pop_front()) {
            let Ok(real) = self.files.canonicalize(&folder) else {
                continue;
            };
            if listed.contains(&real) {
                continue;
            }
            if listed.len() >= MAX_FOLDERS {
                tracing::warn!(
                    dir = %dir.display(),
                    listed = MAX_FOLDERS,
                    "too many folders to look for catalog definitions in"
                );
                break;
            }
            listed.insert(real);
            for entry in self.visible_entries(&folder) {
                if !entry.is_directory() {
                    if entry.path.extension().is_some_and(|ending| ending == "md") {
                        found.push(entry.path);
                    }
                } else if level == depth {
                    // As deep as definitions are looked for.
                } else if entry.symlink {
                    links.push_back((entry.path, level + 1));
                } else {
                    folders.push((entry.path, level + 1));
                }
            }
        }
        found.sort();
        found
    }

    /// The entries of `dir` whose names do not start with `.`, sorted; none when it cannot be
    /// read.
    fn visible_entries(&self, dir: &Path) -> Vec<DirectoryEntry> {
        match self.files.visible_entries(dir) {
            Ok(entries) => entries,
            Err(FilesError::NotFound(_)) => Vec::new(),
            Err(error) => {
                tracing::debug!(dir = %dir.display(), %error, "catalog folder not readable");
                Vec::new()
            }
        }
    }
}
