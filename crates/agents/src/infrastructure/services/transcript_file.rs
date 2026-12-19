//! Opening the files the hooks name (transcripts and what Claude records next to them). Any process
//! of the user can send a hook frame, so nobody vouches for the path: only a regular file is
//! opened, without waiting for one that is not (a FIFO, a device), and only up to a size.
//!
//! The folder is not checked: where Claude keeps its transcripts depends on the environment each
//! CLI ran with (`CLAUDE_CONFIG_DIR`, a wrapper, a project's own shell), which the app does not
//! know for certain, and refusing a moved folder would hide real transcripts.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read};
use std::path::Path;

/// The regular file at `path` (links followed) and its size, of `max_bytes` at most.
pub(crate) fn open(path: &Path, max_bytes: u64) -> io::Result<(File, u64)> {
    // Looked at before opening: opening a device may do something by itself.
    size_of_regular(&fs::metadata(path)?, max_bytes)?;
    let mut options = OpenOptions::new();
    options.read(true);
    // Not waiting for a FIFO put there meanwhile (Windows has none).
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(rustix::fs::OFlags::NONBLOCK.bits().cast_signed());
    }
    let file = options.open(path)?;
    // And on what was opened, in case it was replaced meanwhile.
    let size = size_of_regular(&file.metadata()?, max_bytes)?;
    Ok((file, size))
}

/// The whole text of the regular file at `path`, of `max_bytes` at most.
pub(crate) fn read_text(path: &Path, max_bytes: u64) -> io::Result<String> {
    let (file, size) = open(path, max_bytes)?;
    let mut text = String::new();
    file.take(size).read_to_string(&mut text)?;
    Ok(text)
}

fn size_of_regular(metadata: &fs::Metadata, max_bytes: u64) -> io::Result<u64> {
    if metadata.is_dir() {
        return Err(ErrorKind::IsADirectory.into());
    }
    if !metadata.is_file() {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "not a regular file",
        ));
    }
    if metadata.len() > max_bytes {
        return Err(io::Error::new(
            ErrorKind::FileTooLarge,
            format!("larger than {max_bytes} bytes"),
        ));
    }
    Ok(metadata.len())
}
