use std::path::{Path, PathBuf};

use crate::domain::model::directory_entry::DirectoryEntry;
use crate::domain::types::entry_metadata::EntryMetadata;
use crate::domain::types::file_bytes::FileBytes;
use crate::domain::types::files_error::FilesError;
use crate::domain::types::listing_options::ListingOptions;

/// Port: reading the filesystem. Paths it receives were already checked against the root.
///
/// `read` and `write` act on the very file that was checked: their path is canonical, and when a
/// symlink has taken the place of the file or of one of its folders meanwhile they fail instead
/// of following it.
pub trait FileSystem: Send + Sync {
    /// The canonical form of `path`: absolute, `..` and every symlink resolved.
    ///
    /// # Errors
    ///
    /// `NotFound` when nothing is there.
    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FilesError>;

    /// What is at `path` itself (a symlink is not followed); `None` when nothing is there.
    ///
    /// # Errors
    ///
    /// A `FilesError` when `path` cannot be inspected.
    fn entry_metadata(&self, path: &Path) -> Result<Option<EntryMetadata>, FilesError>;

    /// Every entry directly inside the folder `dir`, each flagged `ignored` when the ignore rules
    /// in effect there (`.gitignore` of the folder and its parents, `.ignore`,
    /// `.git/info/exclude`) match it. Unordered and unfiltered.
    ///
    /// # Errors
    ///
    /// A `FilesError` when `dir` cannot be listed.
    fn list_directory(&self, dir: &Path) -> Result<Vec<DirectoryEntry>, FilesError>;

    /// The content of the regular file at the canonical `path` and its modification time: whole
    /// up to `max` bytes, else its first `max + 1` (so more than `max` says it is larger).
    ///
    /// # Errors
    ///
    /// A `FilesError` when the file cannot be read.
    fn read(&self, path: &Path, max: u64) -> Result<FileBytes, FilesError>;

    /// The bytes of the file at `path` (relative to `root`, or absolute), read through at most
    /// `max + 1` bytes: `TooLarge` (with its size) when it holds more than `max`, never read
    /// whole. The file, symlinks followed, must be inside the canonical `root` (`OutsideRoot`;
    /// `/` as `root` reads anywhere); `NotFound` when nothing is there (the root included),
    /// `NotAFile` for anything but a regular file. Callers decode the text (strictly or not).
    ///
    /// # Errors
    ///
    /// `TooLarge`, `OutsideRoot`, `NotFound` or `NotAFile` as above; a `FilesError` when it cannot
    /// be read.
    fn read_text_capped(&self, root: &Path, path: &Path, max: u64) -> Result<Vec<u8>, FilesError>;

    /// The first `max` bytes at most of the file at `path` (all of a shorter one), found like
    /// `read_text_capped`; never `TooLarge`.
    ///
    /// # Errors
    ///
    /// As `read_text_capped`, never `TooLarge`.
    fn read_head(&self, root: &Path, path: &Path, max: u64) -> Result<Vec<u8>, FilesError>;

    /// The entries directly inside the folder `dir` whose names do not start with `.`, sorted
    /// by name. Ignore rules are not looked at (`ignored` is false), and names that are not
    /// UTF-8 are left out.
    ///
    /// # Errors
    ///
    /// A `FilesError` when `dir` cannot be listed.
    fn visible_entries(&self, dir: &Path) -> Result<Vec<DirectoryEntry>, FilesError>;

    /// Replaces the content of the existing file at the canonical `path` (never creates one);
    /// returns the new modification time (ms since the epoch).
    ///
    /// # Errors
    ///
    /// A `FilesError` when the file is missing or cannot be written.
    fn write(&self, path: &Path, content: &[u8]) -> Result<u64, FilesError>;

    /// Up to `max` files under the folder `root` (any depth, symlinks not followed, `.git`
    /// skipped), honoring `options`.
    ///
    /// # Errors
    ///
    /// A `FilesError` when `root` cannot be walked.
    fn list_files(
        &self,
        root: &Path,
        options: ListingOptions,
        max: usize,
    ) -> Result<Vec<PathBuf>, FilesError>;
}
