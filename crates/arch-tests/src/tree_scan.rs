use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::crate_kind::CrateKind;
use crate::path_collector::PathCollector;
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const UNPARSABLE_FILE: &str = "unparsable-file";
pub(crate) const UNREADABLE_FOLDER: &str = "unreadable-folder";

/// The Tauri composition root, relative to the scanned root.
pub(crate) const COMPOSITION_ROOT: &str = "apps/desktop/src-tauri";

pub(crate) struct Scan {
    pub(crate) index: SourceIndex,
    /// Files that could not be read or parsed, and folders that could not be listed.
    pub(crate) errors: Vec<Violation>,
    pub(crate) files_scanned: usize,
}

/// Reads and parses every `crates/<name>/src/**/*.rs` under `root` (tool and test-support crates
/// excluded) and, when present, the composition root's `src/**/*.rs`. A folder that cannot be
/// listed is an error, never an empty folder.
pub(crate) fn scan(root: &Path) -> Scan {
    let mut scanner = Scanner {
        root,
        files: Vec::new(),
        errors: Vec::new(),
        files_scanned: 0,
    };
    let mut modules = BTreeSet::new();
    for crate_dir in scanner.sorted_entries(&root.join("crates")) {
        let Some(name) = crate_dir.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let kind = CrateKind::of(name);
        let src = crate_dir.join("src");
        if matches!(kind, CrateKind::Tool | CrateKind::TestSupport) || !src.is_dir() {
            continue;
        }
        if kind == CrateKind::Module {
            modules.insert(name.replace('-', "_"));
        }
        scanner.scan_src(&src, kind);
    }
    let composition_root = root.join(COMPOSITION_ROOT).join("src");
    if composition_root.is_dir() {
        scanner.scan_src(&composition_root, CrateKind::CompositionRoot);
    }
    Scan {
        index: SourceIndex::new(scanner.files, modules),
        errors: scanner.errors,
        files_scanned: scanner.files_scanned,
    }
}

struct Scanner<'a> {
    root: &'a Path,
    files: Vec<SourceFile>,
    errors: Vec<Violation>,
    files_scanned: usize,
}

impl Scanner<'_> {
    fn scan_src(&mut self, src: &Path, kind: CrateKind) {
        let mut rust_files = Vec::new();
        self.collect_rust_files(src, &mut rust_files);
        for path in rust_files {
            self.files_scanned += 1;
            match self.load(src, &path, kind) {
                Ok(file) => self.files.push(file),
                Err(violation) => self.errors.push(violation),
            }
        }
    }

    fn load(&self, src: &Path, path: &Path, kind: CrateKind) -> Result<SourceFile, Violation> {
        let display_path = self.display(path);
        let unparsable =
            |line: usize, why: String| Violation::new(UNPARSABLE_FILE, &display_path, line, why);
        let text = fs::read_to_string(path).map_err(|error| unparsable(1, error.to_string()))?;
        let syntax = syn::parse_file(&text).map_err(|error| {
            unparsable(
                error.span().start().line,
                format!("not valid Rust: {error}"),
            )
        })?;
        let components: Vec<String> = path
            .strip_prefix(src)
            .unwrap_or(path)
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        let module = SourceFile::module_of(&components);
        let paths = PathCollector::collect(&syntax, &module);
        Ok(SourceFile {
            kind,
            display_path,
            src_dir: src.to_path_buf(),
            components,
            module,
            syntax,
            paths,
        })
    }

    /// The entries of `dir`, sorted; an error listing it (or one of its entries) is recorded.
    fn sorted_entries(&mut self, dir: &Path) -> Vec<PathBuf> {
        let mut entries = Vec::new();
        match fs::read_dir(dir) {
            Ok(read) => {
                for entry in read {
                    match entry {
                        Ok(entry) => entries.push(entry.path()),
                        Err(error) => self.unreadable(dir, &error),
                    }
                }
            }
            Err(error) => self.unreadable(dir, &error),
        }
        entries.sort();
        entries
    }

    fn unreadable(&mut self, dir: &Path, error: &std::io::Error) {
        let detail = format!("cannot list the folder, so its files are not checked: {error}");
        self.errors.push(Violation::new(
            UNREADABLE_FOLDER,
            &self.display(dir),
            1,
            detail,
        ));
    }

    fn collect_rust_files(&mut self, dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in self.sorted_entries(dir) {
            if entry.is_dir() {
                self.collect_rust_files(&entry, out);
            } else if entry.extension().is_some_and(|ext| ext == "rs") {
                out.push(entry);
            }
        }
    }

    /// `path` relative to the scanned root, `/`-separated.
    fn display(&self, path: &Path) -> String {
        path.strip_prefix(self.root)
            .unwrap_or(path)
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/")
    }
}
