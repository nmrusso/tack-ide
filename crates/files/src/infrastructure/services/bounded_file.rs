//! Reading a small file whose content, type and size nobody vouches for (a repository brings its
//! own ignore files and git pointer files): only a regular file, only up to a limit.

use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, ErrorKind, Read};
use std::path::Path;

/// What a link at the path stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Links {
    /// The file it leads to: for files the user keeps where they like.
    Followed,
    /// Nothing that may be read: for files a repository brings.
    Refused,
}

/// The whole content of the regular file at `path`, of `limit` bytes at most. A link (when
/// `Refused`), a device, a FIFO, a folder or a larger file is an error, and neither blocks nor
/// allocates more than `limit`.
pub(crate) fn read(path: &Path, limit: u64, links: Links) -> io::Result<Vec<u8>> {
    // Looked at before opening: opening a device may do something by itself.
    let found = match links {
        Links::Followed => fs::metadata(path)?,
        Links::Refused => fs::symlink_metadata(path)?,
    };
    ensure_small_regular_file(&found, limit)?;
    let file = open(path, links)?;
    // And on what was opened, in case it was replaced meanwhile.
    ensure_small_regular_file(&file.metadata()?, limit)?;
    let mut content = Vec::new();
    file.take(limit.saturating_add(1))
        .read_to_end(&mut content)?;
    if content.len() as u64 > limit {
        return Err(too_large(limit));
    }
    Ok(content)
}

/// Opened without waiting (a FIFO put there meanwhile has no writer) and, when links are
/// refused, without following one put there meanwhile.
#[cfg(unix)]
fn open(path: &Path, links: Links) -> io::Result<File> {
    use rustix::fs::OFlags;
    use std::os::unix::fs::OpenOptionsExt;

    let flags = match links {
        Links::Followed => OFlags::NONBLOCK,
        Links::Refused => OFlags::NONBLOCK | OFlags::NOFOLLOW,
    };
    OpenOptions::new()
        .read(true)
        .custom_flags(flags.bits().cast_signed())
        .open(path)
}

/// Opened, when links are refused, as the link itself if one was put there meanwhile (Windows has
/// no FIFOs to wait on).
#[cfg(windows)]
fn open(path: &Path, links: Links) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;

    let mut options = OpenOptions::new();
    options.read(true);
    if links == Links::Refused {
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    options.open(path)
}

fn ensure_small_regular_file(metadata: &Metadata, limit: u64) -> io::Result<()> {
    if !metadata.is_file() {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "not a regular file",
        ));
    }
    if metadata.len() > limit {
        return Err(too_large(limit));
    }
    Ok(())
}

fn too_large(limit: u64) -> io::Error {
    io::Error::new(
        ErrorKind::FileTooLarge,
        format!("larger than {limit} bytes"),
    )
}
