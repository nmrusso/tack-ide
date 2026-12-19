use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use shared::FailureCause;

use crate::application::ports::preview_files::PreviewFiles;
use crate::domain::types::run_error::RunError;

/// How long a snapshot is kept: older ones are deleted when the app starts.
const SNAPSHOT_MAX_AGE: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// `PreviewFiles` under a root folder (the app's data folder `…/tack-ide/preview`):
/// `profiles/<worktree hash>/` per worktree (`profiles/default` for none) and
/// `snapshots/<millis>-<n>.png`, which only the user can read. A snapshot is any `.png` directly in `snapshots/`; those last
/// modified more than `SNAPSHOT_MAX_AGE` ago are deleted when it is built (once, at startup).
pub(crate) struct FsPreviewFiles {
    root: PathBuf,
    counter: AtomicU64,
}

impl FsPreviewFiles {
    /// Blocking: prunes the old snapshots.
    pub(crate) fn new(root: PathBuf) -> Self {
        let files = Self {
            root,
            counter: AtomicU64::new(0),
        };
        files.prune_snapshots(SystemTime::now());
        files
    }

    fn snapshots(&self) -> PathBuf {
        self.root.join("snapshots")
    }

    /// Deletes the snapshots last modified more than `SNAPSHOT_MAX_AGE` before `now`. One that
    /// cannot be read or deleted is left (and logged); no folder yet means nothing to prune.
    fn prune_snapshots(&self, now: SystemTime) {
        let Ok(entries) = fs::read_dir(self.snapshots()) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let expired = entry
                .metadata()
                .ok()
                .filter(fs::Metadata::is_file)
                .and_then(|metadata| metadata.modified().ok())
                .and_then(|modified| now.duration_since(modified).ok())
                .is_some_and(|age| age > SNAPSHOT_MAX_AGE);
            if expired
                && is_png(&path)
                && let Err(error) = fs::remove_file(&path)
            {
                tracing::warn!(%error, path = %path.display(), "cannot delete an old preview snapshot");
            }
        }
    }
}

impl PreviewFiles for FsPreviewFiles {
    fn profile_dir(&self, worktree: Option<&Path>) -> PathBuf {
        let name = worktree.map_or_else(
            || "default".to_owned(),
            |worktree| {
                let folder = worktree
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default()
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || "-_".contains(*c))
                    .take(40)
                    .collect::<String>();
                format!(
                    "{folder}-{:016x}",
                    fnv1a(worktree.as_os_str().as_encoded_bytes())
                )
            },
        );
        self.root.join("profiles").join(name)
    }

    fn save_snapshot(&self, png: &[u8]) -> Result<PathBuf, RunError> {
        let folder = self.snapshots();
        fs::create_dir_all(&folder).map_err(|error| RunError::Files(FailureCause::new(error)))?;
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        let n = self.counter.fetch_add(1, Ordering::Relaxed);
        let path = folder.join(format!("{millis}-{n}.png"));
        write_private(&path, png).map_err(|error| RunError::Files(FailureCause::new(error)))?;
        Ok(path)
    }

    fn read_snapshot(&self, path: &Path) -> Result<Vec<u8>, RunError> {
        if !self.is_snapshot(path) {
            return Err(RunError::NotASnapshot(path.display().to_string()));
        }
        fs::read(path).map_err(|error| RunError::Files(FailureCause::new(error)))
    }

    fn is_snapshot(&self, path: &Path) -> bool {
        let Ok(folder) = self.snapshots().canonicalize() else {
            return false;
        };
        is_png(path)
            && path
                .canonicalize()
                .is_ok_and(|path| path.parent() == Some(folder.as_path()) && path.is_file())
    }
}

/// Writes the new file `path`, readable by the user only wherever its folder is (a page may show
/// what is nobody else's business; on Windows, the access list of its folder, which is the
/// user's). Fails when it exists.
fn write_private(path: &Path, content: &[u8]) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)?.write_all(content)
}

fn is_png(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "png")
}

/// FNV-1a (64 bits): stable across builds, so a worktree keeps its profile folder.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}
