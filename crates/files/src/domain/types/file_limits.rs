//! Fixed limits of the Files module.

/// Files larger than this are not opened in the editor (a notice is shown instead).
pub const MAX_TEXT_FILE_BYTES: u64 = 5 * 1024 * 1024;

/// Images larger than this are not shown: a capture of a whole 4K or Retina screen fits.
pub const MAX_IMAGE_FILE_BYTES: u64 = 32 * 1024 * 1024;

/// How many bytes are inspected to tell a binary file from a text file.
pub const BINARY_SNIFF_BYTES: usize = 8 * 1024;

/// Results of a file search when the request does not say.
pub const DEFAULT_FIND_LIMIT: usize = 50;

/// Most results a file search returns, whatever the request says.
pub const MAX_FIND_LIMIT: usize = 200;

/// Most files a search looks at, so a huge tree cannot stall it.
pub const MAX_FIND_SCANNED: usize = 100_000;

/// Most `copy N` names tried when duplicating before giving up.
pub const MAX_DUPLICATE_ATTEMPTS: u32 = 1_000;

/// Most folders inside one another a duplicate copies (each level keeps two folders open).
pub const MAX_COPY_DEPTH: usize = 200;

/// Most changed paths one `FilesChanged` lists; beyond that it reports the root (refresh all).
pub const MAX_CHANGED_PATHS: usize = 512;
