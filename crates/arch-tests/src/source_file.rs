use std::path::PathBuf;

use crate::crate_kind::CrateKind;
use crate::path_ref::PathRef;

/// A parsed source file of a scanned crate, with what the rules need to know about it.
pub(crate) struct SourceFile {
    pub(crate) kind: CrateKind,
    /// Relative to the scanned root, `/`-separated: `crates/sessions/src/domain/model/session.rs`
    /// (`apps/desktop/src-tauri/src/lib.rs` in the composition root).
    pub(crate) display_path: String,
    /// The crate's `src/` folder on disk (with `components`, the file's key in the
    /// [`SourceIndex`](crate::source_index::SourceIndex)).
    pub(crate) src_dir: PathBuf,
    /// Path components under `src/`: `["domain", "model", "session.rs"]`.
    pub(crate) components: Vec<String>,
    /// The Rust module this file defines: `["domain", "model", "session"]` (`[]` for `lib.rs`).
    pub(crate) module: Vec<String>,
    pub(crate) syntax: syn::File,
    pub(crate) paths: Vec<PathRef>,
}

impl SourceFile {
    /// The layer of a module-crate file (`Some("domain")`), `None` for root files and other crates.
    pub(crate) fn layer(&self) -> Option<&str> {
        match self.kind {
            CrateKind::Module => self
                .module
                .first()
                .map(String::as_str)
                .filter(|first| crate::layout::sublayers_of(first).is_some()),
            CrateKind::Kernel
            | CrateKind::StorageKernel
            | CrateKind::ProcessKernel
            | CrateKind::Tool
            | CrateKind::TestSupport
            | CrateKind::CompositionRoot => None,
        }
    }

    /// True if this module-crate file defines a module strictly inside `layer/sublayer`
    /// (a file of the sublayer, not its `mod.rs`).
    pub(crate) fn is_file_of_sublayer(&self, layer: &str, sublayer: &str) -> bool {
        self.kind == CrateKind::Module
            && self.module.len() == 3
            && self.module[0] == layer
            && self.module[1] == sublayer
    }

    /// The module path for the given components under `src/`.
    pub(crate) fn module_of(components: &[String]) -> Vec<String> {
        let Some((file, dirs)) = components.split_last() else {
            return Vec::new();
        };
        let stem = file.strip_suffix(".rs").unwrap_or(file);
        let mut module = dirs.to_vec();
        let is_root = dirs.is_empty() && (stem == "lib" || stem == "main");
        if stem != "mod" && !is_root {
            module.push(stem.to_owned());
        }
        module
    }
}
