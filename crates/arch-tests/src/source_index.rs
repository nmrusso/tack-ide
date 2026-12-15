use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use crate::source_file::SourceFile;

/// Every file the scan parsed, so a rule can look at another file of the tree (a sibling, the
/// file a re-export points to) without reading the disk again, and the names of the module
/// crates (to tell another module's paths from any external crate's).
pub(crate) struct SourceIndex {
    files: Vec<SourceFile>,
    /// `(src_dir, components under src/)` → position in `files`.
    by_location: HashMap<(PathBuf, Vec<String>), usize>,
    /// Crate names (`-` read as `_`) of the layered module crates.
    modules: BTreeSet<String>,
}

impl SourceIndex {
    pub(crate) fn new(files: Vec<SourceFile>, modules: BTreeSet<String>) -> Self {
        let by_location = files
            .iter()
            .enumerate()
            .map(|(position, file)| ((file.src_dir.clone(), file.components.clone()), position))
            .collect();
        Self {
            files,
            by_location,
            modules,
        }
    }

    pub(crate) fn files(&self) -> &[SourceFile] {
        &self.files
    }

    /// The parsed file at `components` under the crate's `src_dir` (`["domain", "services",
    /// "session_clock.rs"]`), if it was scanned and parsed.
    pub(crate) fn file_at(&self, src_dir: &Path, components: &[&str]) -> Option<&SourceFile> {
        let key = (
            src_dir.to_path_buf(),
            components.iter().map(ToString::to_string).collect(),
        );
        self.by_location
            .get(&key)
            .map(|&position| &self.files[position])
    }

    /// True if `crate_name` (as written in a path) is one of the scanned module crates.
    pub(crate) fn is_module(&self, crate_name: &str) -> bool {
        self.modules.contains(crate_name)
    }
}
