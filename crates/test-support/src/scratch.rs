use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

/// A fresh, empty directory (canonical path), removed with everything in it on drop.
#[derive(Debug)]
pub struct ScratchDir {
    /// Held only for its removal on drop.
    _dir: TempDir,
    /// `dir`'s canonical path (the system temp dir may be reached through a symlink).
    path: PathBuf,
}

impl ScratchDir {
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes `contents` (text or bytes) to `relative` (creating its folders); returns its path.
    pub fn write(&self, relative: &str, contents: impl AsRef<[u8]>) -> PathBuf {
        let path = self.path.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("folders");
        }
        fs::write(&path, contents).expect("written");
        path
    }

    /// The folder `relative` in here (created with its parents); returns its path.
    pub fn folder(&self, relative: &str) -> PathBuf {
        let folder = self.path.join(relative);
        fs::create_dir_all(&folder).expect("folder");
        folder
    }

    fn from(dir: TempDir) -> Self {
        let path = dunce::canonicalize(dir.path()).expect("canonical scratch dir");
        Self { _dir: dir, path }
    }
}

/// A scratch directory under the system temp dir.
pub fn scratch_dir() -> ScratchDir {
    ScratchDir::from(builder().tempdir().expect("scratch dir"))
}

/// A scratch directory under `parent` (e.g. `/tmp` for a Unix socket, whose path is limited
/// to ~108 bytes).
pub fn scratch_dir_in(parent: &Path) -> ScratchDir {
    ScratchDir::from(builder().tempdir_in(parent).expect("scratch dir"))
}

fn builder() -> tempfile::Builder<'static, 'static> {
    let mut builder = tempfile::Builder::new();
    builder.prefix("tack-");
    builder
}
