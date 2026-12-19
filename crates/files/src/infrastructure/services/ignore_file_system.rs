use std::ffi::{OsStr, OsString};
use std::fs::{self, File, Metadata};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::application::ports::file_system::FileSystem;
use crate::domain::model::directory_entry::DirectoryEntry;
use crate::domain::types::entry_kind::EntryKind;
use crate::domain::types::entry_metadata::EntryMetadata;
use crate::domain::types::file_bytes::FileBytes;
use crate::domain::types::files_error::FilesError;
use crate::domain::types::listing_options::ListingOptions;
use crate::infrastructure::mappers::io_error_mapper::{self, PathIoError};
#[cfg(unix)]
use crate::infrastructure::services::file_ownership::FileOwnership;
use crate::infrastructure::services::folder_handle::FolderHandle;
use crate::infrastructure::services::ignore_matchers::IgnoreMatchers;
use crate::infrastructure::services::ignore_rules::IgnoreRules;
use crate::infrastructure::services::operation_step::OperationStep;
use crate::infrastructure::services::save_fault::SaveFault;
use crate::infrastructure::services::save_strategy::SaveStrategy;
use crate::infrastructure::services::step_hook::StepHook;

/// `FileSystem` on the local disk (`std::fs`), with ignore rules from the `ignore` crate. Files are
/// read and saved through the open folder that holds them (`FolderHandle`).
pub(crate) struct IgnoreFileSystem {
    rules: Arc<IgnoreRules>,
    matchers: IgnoreMatchers,
    /// What its saves fail at (tests only; `None` in the app).
    save_fault: Option<SaveFault>,
    /// What a test does while it reads or saves (nothing in the app).
    steps: StepHook,
}

impl IgnoreFileSystem {
    pub(crate) fn new(rules: Arc<IgnoreRules>) -> Self {
        Self {
            matchers: IgnoreMatchers::new(rules.clone()),
            rules,
            save_fault: None,
            steps: StepHook::default(),
        }
    }

    /// Its saves meet `fault` (tests only).
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn with_save_fault(mut self, fault: SaveFault) -> Self {
        self.save_fault = Some(fault);
        self
    }

    /// Its reads and saves stop at `steps` (tests only).
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn with_step_hook(mut self, steps: StepHook) -> Self {
        self.steps = steps;
        self
    }

    fn meets(&self, fault: SaveFault) -> bool {
        self.save_fault == Some(fault)
    }

    /// Fails as the step `fault` names is refused to an unprivileged user, when a test asks so.
    fn refuse_if(&self, fault: SaveFault) -> io::Result<()> {
        if self.meets(fault) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{fault:?} refused (injected by a test)"),
            ));
        }
        Ok(())
    }

    /// The folder holding the canonical `path`, open, and the name of `path` in it.
    fn folder_of<'a>(&self, path: &'a Path) -> Result<(FolderHandle, &'a OsStr), FilesError> {
        self.steps.reached(OperationStep::PathChecked);
        let opened = FolderHandle::holding(path)?;
        self.steps.reached(OperationStep::FolderOpened);
        Ok(opened)
    }

    /// The regular file at `path` (relative to `root`, or absolute) opened for reading, and the
    /// path as requested; it must resolve inside the canonical `root`.
    fn open_inside(&self, root: &Path, path: &Path) -> Result<(File, PathBuf), FilesError> {
        let requested = root.join(path);
        let failed = |error: io::Error| FilesError::from(PathIoError::new(&requested, error));
        let canonical_root =
            dunce::canonicalize(root).map_err(|error| PathIoError::new(root, error))?;
        let file = dunce::canonicalize(&requested).map_err(failed)?;
        if !file.starts_with(&canonical_root) {
            return Err(FilesError::OutsideRoot(requested.display().to_string()));
        }
        let (folder, name) = self.folder_of(&file)?;
        let opened = folder.read_file(name).map_err(failed)?;
        Ok((opened, requested))
    }

    /// At most `max` bytes of `file`.
    fn read_up_to(file: &File, shown: &Path, max: u64) -> Result<Vec<u8>, FilesError> {
        let mut bytes = Vec::new();
        file.take(max)
            .read_to_end(&mut bytes)
            .map_err(|error| PathIoError::new(shown, error))?;
        Ok(bytes)
    }

    fn metadata(path: &Path) -> Result<Option<EntryMetadata>, FilesError> {
        let own = match fs::symlink_metadata(path) {
            Ok(own) => own,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(FilesError::from(PathIoError::new(path, error))),
        };
        let symlink = own.file_type().is_symlink();
        let target = if symlink {
            fs::metadata(path).ok()
        } else {
            Some(own)
        };
        Ok(Some(match target {
            Some(target) => EntryMetadata {
                kind: if target.is_dir() {
                    EntryKind::Directory
                } else {
                    EntryKind::File
                },
                symlink,
                size: if target.is_dir() { 0 } else { target.len() },
                modified_ms: io_error_mapper::millis(target.modified()),
            },
            // A broken link.
            None => EntryMetadata {
                kind: EntryKind::File,
                symlink,
                size: 0,
                modified_ms: 0,
            },
        }))
    }

    /// Writes `content` to a new file next to the file `name` of `folder`, then renames it over
    /// `name`: at any failure `name` still holds its previous bytes and the new file is removed.
    /// Returns the new modification time, or `None` (nothing changed) when the new file cannot
    /// stand in for `original` (`SaveStrategy`): then only writing in place keeps what it would
    /// lose.
    fn replace(
        &self,
        folder: &FolderHandle,
        name: &OsStr,
        original: &Metadata,
        content: &[u8],
    ) -> io::Result<Option<u64>> {
        self.refuse_if(SaveFault::CreateTemp)?;
        let (temp_name, temp) = Self::create_sibling(folder)?;
        let replaced = self.strategy(&temp, original).and_then(|strategy| {
            if !strategy.is_atomic() {
                return Ok(None);
            }
            let modified_ms = Self::fill(temp, original, content)?;
            folder.replace(&temp_name, name)?;
            Ok(Some(modified_ms))
        });
        if matches!(replaced, Ok(Some(_))) {
            // The file is already replaced: a rename that cannot be made durable is only logged.
            if let Err(error) = folder.sync() {
                tracing::debug!(name = %name.display(), %error, "folder not synced after save");
            }
        } else {
            // Ours, never renamed over anything.
            folder.remove_file(&temp_name).ok();
        }
        replaced
    }

    /// How `original` is saved, given who owns `temp` (the owner new files get); `temp` is
    /// given `original`'s group when that is what it takes.
    #[cfg(unix)]
    fn strategy(&self, temp: &File, original: &Metadata) -> io::Result<SaveStrategy> {
        use std::os::unix::fs::{MetadataExt, fchown};

        let made = temp.metadata()?;
        let mut file = FileOwnership {
            uid: original.uid(),
            gid: original.gid(),
            links: original.nlink(),
        };
        if self.meets(SaveFault::ForeignOwner) {
            file.uid = made.uid().wrapping_add(1);
        }
        Ok(SaveStrategy::choose(file, (made.uid(), made.gid()), || {
            // Its owner may give it any group they belong to.
            fchown(temp, None, Some(original.gid())).is_ok()
        }))
    }

    /// How `original` is saved on Windows: in place, always. A replacement would get the access
    /// list of its folder, not the file's own, and leave the file's other names (hard links) and
    /// alternate streams behind; Windows tells none of them to safe, stable code.
    #[cfg(not(unix))]
    #[expect(
        clippy::unnecessary_wraps,
        clippy::unused_self,
        reason = "the same signature as where the owners are read and compared"
    )]
    fn strategy(&self, _temp: &File, _original: &Metadata) -> io::Result<SaveStrategy> {
        Ok(SaveStrategy::InPlace)
    }

    /// Gives `temp` the permissions of `original` and `content`, flushed to disk. Returns its
    /// modification time.
    fn fill(mut temp: File, original: &Metadata, content: &[u8]) -> io::Result<u64> {
        temp.set_permissions(original.permissions())?;
        temp.write_all(content)?;
        temp.sync_all()?;
        Ok(io_error_mapper::millis(temp.metadata()?.modified()))
    }

    /// Writes `content` over `file` itself (truncated first), flushed to disk: it keeps its
    /// inode, so its owner, its hard links and its extended attributes, but a failure halfway
    /// leaves it half-written. Returns its modification time.
    fn overwrite(mut file: File, content: &[u8]) -> io::Result<u64> {
        file.set_len(0)?;
        file.write_all(content)?;
        file.sync_all()?;
        Ok(io_error_mapper::millis(file.metadata()?.modified()))
    }

    /// A new, empty, hidden file in `folder`; never an existing one. Its name has a fixed
    /// length, so a file with a name at the filesystem's limit can still be saved.
    fn create_sibling(folder: &FolderHandle) -> io::Result<(OsString, File)> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let process = std::process::id();
        loop {
            let attempt = COUNTER.fetch_add(1, Ordering::Relaxed);
            let name = OsString::from(format!(".tack-ide-save.{process}.{attempt}"));
            match folder.create_file(&name) {
                Ok(file) => return Ok((name, file)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
    }
}

impl FileSystem for IgnoreFileSystem {
    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FilesError> {
        dunce::canonicalize(path).map_err(|error| FilesError::from(PathIoError::new(path, error)))
    }

    fn entry_metadata(&self, path: &Path) -> Result<Option<EntryMetadata>, FilesError> {
        Self::metadata(path)
    }

    fn list_directory(&self, dir: &Path) -> Result<Vec<DirectoryEntry>, FilesError> {
        let read = fs::read_dir(dir).map_err(|error| PathIoError::new(dir, error))?;
        let mut names = Vec::new();
        let mut entries = Vec::new();
        for item in read {
            // An entry removed while listing is just not listed.
            let Ok(item) = item else { continue };
            let path = item.path();
            let Ok(Some(metadata)) = Self::metadata(&path) else {
                continue;
            };
            let file_name = item.file_name();
            entries.push(DirectoryEntry {
                name: file_name.to_string_lossy().into_owned(),
                ignored: false,
                kind: metadata.kind,
                symlink: metadata.symlink,
                size: metadata.size,
                path,
            });
            names.push(file_name);
        }
        let children: Vec<(&OsStr, bool)> = names
            .iter()
            .zip(&entries)
            .map(|(name, entry)| (name.as_os_str(), entry.is_directory() && !entry.symlink))
            .collect();
        let ignored = self.matchers.ignored(dir, &children);
        for (entry, ignored) in entries.iter_mut().zip(ignored) {
            entry.ignored = ignored;
        }
        Ok(entries)
    }

    fn read(&self, path: &Path) -> Result<FileBytes, FilesError> {
        let failed = |error: io::Error| FilesError::from(PathIoError::new(path, error));
        let (folder, name) = self.folder_of(path)?;
        let mut file = folder.read_file(name).map_err(failed)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(failed)?;
        let modified_ms = file
            .metadata()
            .map_or(0, |metadata| io_error_mapper::millis(metadata.modified()));
        Ok(FileBytes { bytes, modified_ms })
    }

    fn read_text_capped(&self, root: &Path, path: &Path, max: u64) -> Result<Vec<u8>, FilesError> {
        let (file, shown) = self.open_inside(root, path)?;
        let bytes = Self::read_up_to(&file, &shown, max.saturating_add(1))?;
        let read = bytes.len() as u64;
        if read > max {
            let size = file
                .metadata()
                .map_or(read, |metadata| metadata.len().max(read));
            return Err(FilesError::TooLarge {
                path: shown.display().to_string(),
                size,
                limit: max,
            });
        }
        Ok(bytes)
    }

    fn read_head(&self, root: &Path, path: &Path, max: u64) -> Result<Vec<u8>, FilesError> {
        let (file, shown) = self.open_inside(root, path)?;
        Self::read_up_to(&file, &shown, max)
    }

    fn visible_entries(&self, dir: &Path) -> Result<Vec<DirectoryEntry>, FilesError> {
        let read = fs::read_dir(dir).map_err(|error| PathIoError::new(dir, error))?;
        let mut entries: Vec<DirectoryEntry> = read
            // An entry removed while listing is just not listed.
            .filter_map(Result::ok)
            .filter_map(|item| {
                let name = item.file_name().into_string().ok()?;
                let path = item.path();
                let metadata = Self::metadata(&path).ok().flatten()?;
                Some(DirectoryEntry {
                    name,
                    ignored: false,
                    kind: metadata.kind,
                    symlink: metadata.symlink,
                    size: metadata.size,
                    path,
                })
            })
            .filter(|entry| !entry.is_hidden())
            .collect();
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(entries)
    }

    fn write(&self, path: &Path, content: &[u8]) -> Result<u64, FilesError> {
        let failed = |error: io::Error| FilesError::from(PathIoError::new(path, error));
        let (folder, name) = self.folder_of(path)?;
        // Opened for writing to keep the in-place rules: the file must exist and be writable (a
        // read-only file is refused, never replaced). Written to only when it cannot be replaced.
        let file = self
            .refuse_if(SaveFault::OpenTarget)
            .and_then(|()| folder.write_file(name))
            .map_err(failed)?;
        let original = file.metadata().map_err(failed)?;
        match self
            .replace(&folder, name, &original, content)
            .map_err(failed)?
        {
            Some(modified_ms) => Ok(modified_ms),
            None => Self::overwrite(file, content).map_err(failed),
        }
    }

    fn list_files(
        &self,
        root: &Path,
        options: ListingOptions,
        max: usize,
    ) -> Result<Vec<PathBuf>, FilesError> {
        Ok(self
            .rules
            .walk(root, options, None)
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_some_and(|kind| !kind.is_dir()))
            .map(ignore::DirEntry::into_path)
            .take(max)
            .collect())
    }
}
