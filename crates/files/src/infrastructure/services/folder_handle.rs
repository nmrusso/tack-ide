use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io;
#[cfg(target_os = "linux")]
use std::os::fd::AsRawFd;
#[cfg(unix)]
use std::os::fd::OwnedFd;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
#[cfg(target_vendor = "apple")]
use std::os::unix::ffi::OsStringExt;
use std::path::{Component, Path, PathBuf};

#[cfg(unix)]
use rustix::fs::{AtFlags, Dev, Dir, FileType, Mode, OFlags, RenameFlags, Stat};
#[cfg(unix)]
use rustix::io::Errno;

use crate::domain::types::files_error::FilesError;
use crate::infrastructure::mappers::io_error_mapper::PathIoError;

/// An open folder, and what can be done to the entries directly inside it.
///
/// It is reached one folder at a time from `/`, never through a symlink, so a canonical path
/// either opens the very folder that was checked or fails. Entries are then named relative to
/// the open folder: whatever another process puts at its path meanwhile, an operation stays in
/// it. An entry that is a symlink is acted on as a link, never followed.
#[cfg(unix)]
pub(crate) struct FolderHandle(OwnedFd);

#[cfg(unix)]
impl FolderHandle {
    /// Enough to act inside the folder, with search permission only (as by path).
    #[cfg(target_os = "linux")]
    const FOLDER: OFlags = OFlags::PATH
        .union(OFlags::DIRECTORY)
        .union(OFlags::NOFOLLOW)
        .union(OFlags::CLOEXEC);

    /// Enough to act inside the folder. There is no `O_PATH` here: the folder is opened to read,
    /// which needs read permission on it too, not only search permission.
    #[cfg(not(target_os = "linux"))]
    const FOLDER: OFlags = OFlags::RDONLY
        .union(OFlags::DIRECTORY)
        .union(OFlags::NOFOLLOW)
        .union(OFlags::CLOEXEC);

    /// The folder at the canonical `path`.
    pub(crate) fn open(path: &Path) -> Result<Self, FilesError> {
        let mut walked = PathBuf::from("/");
        let mut folder = rustix::fs::open(&walked, Self::FOLDER, Mode::empty())
            .map(Self)
            .map_err(|error| PathIoError::new(&walked, error.into()))?;
        for component in path.components() {
            match component {
                Component::RootDir => {}
                Component::Normal(name) => {
                    walked.push(name);
                    folder = folder
                        .folder(name)
                        .map_err(|error| PathIoError::new(&walked, error))?;
                }
                Component::Prefix(_) | Component::CurDir | Component::ParentDir => {
                    let error = io::Error::new(io::ErrorKind::InvalidInput, "not a canonical path");
                    return Err(PathIoError::new(path, error).into());
                }
            }
        }
        Ok(folder)
    }

    /// The folder holding the entry at the canonical `path`, and the entry's name in it.
    pub(crate) fn holding(path: &Path) -> Result<(Self, &OsStr), FilesError> {
        match (path.parent(), path.file_name()) {
            (Some(parent), Some(name)) => Ok((Self::open(parent)?, name)),
            _ => Err(FilesError::NotAFile(path.display().to_string())),
        }
    }

    /// The folder `name`.
    pub(crate) fn folder(&self, name: &OsStr) -> io::Result<Self> {
        Ok(Self(rustix::fs::openat(
            &self.0,
            name,
            Self::FOLDER,
            Mode::empty(),
        )?))
    }

    /// The names of every entry.
    pub(crate) fn names(&self) -> io::Result<Vec<OsString>> {
        let mut names = Vec::new();
        for entry in Dir::new(self.readable()?)? {
            let entry = entry?;
            let name = entry.file_name().to_bytes();
            if name != b"." && name != b".." {
                names.push(OsStr::from_bytes(name).to_owned());
            }
        }
        Ok(names)
    }

    pub(crate) fn kind(&self, name: &OsStr) -> io::Result<FileType> {
        Ok(FileType::from_raw_mode(self.stat(name)?.st_mode))
    }

    /// Which entry `name` is now (device and inode); `None` when it cannot be told.
    pub(crate) fn identity(&self, name: &OsStr) -> Option<(Dev, u64)> {
        self.stat(name).ok().map(|stat| (stat.st_dev, stat.st_ino))
    }

    /// The regular file `name`, to read.
    pub(crate) fn read_file(&self, name: &OsStr) -> io::Result<File> {
        self.regular_file(name, OFlags::RDONLY)
    }

    /// The existing regular file `name`, to write (not truncated).
    pub(crate) fn write_file(&self, name: &OsStr) -> io::Result<File> {
        self.regular_file(name, OFlags::WRONLY)
    }

    /// A new, empty file `name`, to write; never an existing one.
    pub(crate) fn create_file(&self, name: &OsStr) -> io::Result<File> {
        let flags =
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let mode = Mode::from_raw_mode(0o666);
        Ok(rustix::fs::openat(&self.0, name, flags, mode)?.into())
    }

    /// A new folder `name`; not opened.
    pub(crate) fn create_folder(&self, name: &OsStr) -> io::Result<()> {
        Ok(rustix::fs::mkdirat(
            &self.0,
            name,
            Mode::from_raw_mode(0o777),
        )?)
    }

    /// A new symlink `name`, pointing where the symlink `original` of `from` does.
    pub(crate) fn copy_link(&self, name: &OsStr, from: &Self, original: &OsStr) -> io::Result<()> {
        let target = rustix::fs::readlinkat(&from.0, original, Vec::new())?;
        Ok(rustix::fs::symlinkat(target, &self.0, name)?)
    }

    /// Moves the entry `name` to `to` as `new_name`; `AlreadyExists` when something is there.
    pub(crate) fn rename(&self, name: &OsStr, to: &Self, new_name: &OsStr) -> io::Result<()> {
        match rustix::fs::renameat_with(&self.0, name, &to.0, new_name, RenameFlags::NOREPLACE) {
            // A filesystem (or kernel) that cannot refuse by itself: looked at just before.
            Err(Errno::INVAL | Errno::NOSYS | Errno::OPNOTSUPP) => {
                if to.stat(new_name).is_ok() {
                    return Err(io::ErrorKind::AlreadyExists.into());
                }
                Ok(rustix::fs::renameat(&self.0, name, &to.0, new_name)?)
            }
            renamed => Ok(renamed?),
        }
    }

    /// Puts the file `name` in the place of `replaced`, in one step.
    pub(crate) fn replace(&self, name: &OsStr, replaced: &OsStr) -> io::Result<()> {
        Ok(rustix::fs::renameat(&self.0, name, &self.0, replaced)?)
    }

    pub(crate) fn remove_file(&self, name: &OsStr) -> io::Result<()> {
        Ok(rustix::fs::unlinkat(&self.0, name, AtFlags::empty())?)
    }

    /// Makes the changes to its entries durable.
    pub(crate) fn sync(&self) -> io::Result<()> {
        File::from(self.readable()?).sync_all()
    }

    /// A path to the entry `name` for what takes nothing but a path.
    pub(crate) fn path_to(&self, name: &OsStr) -> io::Result<PathBuf> {
        Ok(self.path()?.join(name))
    }

    /// A path to this folder: it leads to the open folder wherever it is by then, and is valid
    /// while the handle lives.
    #[cfg(target_os = "linux")]
    #[expect(
        clippy::unnecessary_wraps,
        reason = "the same signature as where the path is asked for and can fail"
    )]
    fn path(&self) -> io::Result<PathBuf> {
        Ok(PathBuf::from(format!(
            "/proc/self/fd/{}",
            self.0.as_raw_fd()
        )))
    }

    /// Where this folder is now (`F_GETPATH`; there is no `/proc` here): a later move of the
    /// folder is not followed.
    #[cfg(target_vendor = "apple")]
    fn path(&self) -> io::Result<PathBuf> {
        let path = rustix::fs::getpath(&self.0)?;
        Ok(PathBuf::from(OsString::from_vec(path.into_bytes())))
    }

    /// The folder itself, open for reading (the handle only reaches its entries).
    fn readable(&self) -> io::Result<OwnedFd> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
        Ok(rustix::fs::openat(&self.0, ".", flags, Mode::empty())?)
    }

    fn stat(&self, name: &OsStr) -> io::Result<Stat> {
        Ok(rustix::fs::statat(
            &self.0,
            name,
            AtFlags::SYMLINK_NOFOLLOW,
        )?)
    }

    fn regular_file(&self, name: &OsStr, access: OFlags) -> io::Result<File> {
        // The kind `FilesError::NotAFile` is mapped from.
        let not_a_file = || io::Error::new(io::ErrorKind::IsADirectory, "not a regular file");
        // Looked at before opening: opening a device can have effects of its own.
        if !self.kind(name)?.is_file() {
            return Err(not_a_file());
        }
        // And on what was opened, in case it was replaced meanwhile; `NONBLOCK` so a FIFO put
        // there does not wait for its other end.
        let flags = access | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let file = File::from(rustix::fs::openat(&self.0, name, flags, Mode::empty())?);
        if !file.metadata()?.is_file() {
            return Err(not_a_file());
        }
        Ok(file)
    }
}

/// An open folder, and what can be done to the entries directly inside it (Windows).
///
/// It is reached one folder at a time from the drive's root, never through a link (a symbolic
/// link or a junction), so a canonical path either opens the very folder that was checked or
/// fails. Windows names entries only by path, so the folder and every folder above it are held
/// open without sharing deletion: until the handle is dropped none of them can be renamed,
/// removed or replaced by a link, and the path keeps leading to them. An entry that is a link is
/// acted on as a link, never followed.
#[cfg(windows)]
pub(crate) struct FolderHandle {
    /// Where the folder is, which cannot change while it is held.
    path: PathBuf,
    held: std::sync::Arc<HeldFolder>,
}

/// A folder held open, and the folder above it.
#[cfg(windows)]
struct HeldFolder {
    _folder: File,
    _parent: Option<std::sync::Arc<Self>>,
}

#[cfg(windows)]
impl FolderHandle {
    /// The folder at the canonical `path`.
    pub(crate) fn open(path: &Path) -> Result<Self, FilesError> {
        let not_canonical = || {
            let error = io::Error::new(io::ErrorKind::InvalidInput, "not a canonical path");
            FilesError::from(PathIoError::new(path, error))
        };
        let mut components = path.components();
        let mut walked = PathBuf::new();
        match (components.next(), components.next()) {
            (Some(Component::Prefix(drive)), Some(Component::RootDir)) => {
                walked.push(drive.as_os_str());
                walked.push(Component::RootDir);
            }
            _ => return Err(not_canonical()),
        }
        let mut folder =
            Self::hold(walked.clone(), None).map_err(|error| PathIoError::new(&walked, error))?;
        for component in components {
            let Component::Normal(name) = component else {
                return Err(not_canonical());
            };
            walked.push(name);
            folder = folder
                .folder(name)
                .map_err(|error| PathIoError::new(&walked, error))?;
        }
        Ok(folder)
    }

    /// The folder holding the entry at the canonical `path`, and the entry's name in it.
    pub(crate) fn holding(path: &Path) -> Result<(Self, &OsStr), FilesError> {
        match (path.parent(), path.file_name()) {
            (Some(parent), Some(name)) => Ok((Self::open(parent)?, name)),
            _ => Err(FilesError::NotAFile(path.display().to_string())),
        }
    }

    /// The folder `name`.
    pub(crate) fn folder(&self, name: &OsStr) -> io::Result<Self> {
        Self::hold(self.path.join(name), Some(self.held.clone()))
    }

    /// The names of every entry.
    pub(crate) fn names(&self) -> io::Result<Vec<OsString>> {
        std::fs::read_dir(&self.path)?
            .map(|entry| entry.map(|entry| entry.file_name()))
            .collect()
    }

    pub(crate) fn kind(&self, name: &OsStr) -> io::Result<std::fs::FileType> {
        Ok(std::fs::symlink_metadata(self.path.join(name))?.file_type())
    }

    /// Which entry `name` is now, as far as its creation time tells (Windows tells a file's
    /// index only to unstable or `unsafe` code); `None` when it cannot be told.
    pub(crate) fn identity(&self, name: &OsStr) -> Option<std::time::SystemTime> {
        std::fs::symlink_metadata(self.path.join(name))
            .and_then(|metadata| metadata.created())
            .ok()
    }

    /// The regular file `name`, to read.
    pub(crate) fn read_file(&self, name: &OsStr) -> io::Result<File> {
        self.regular_file(name, std::fs::OpenOptions::new().read(true))
    }

    /// The existing regular file `name`, to write (not truncated).
    pub(crate) fn write_file(&self, name: &OsStr) -> io::Result<File> {
        self.regular_file(name, std::fs::OpenOptions::new().write(true))
    }

    /// A new, empty file `name`, to write; never an existing one (nor a link there).
    pub(crate) fn create_file(&self, name: &OsStr) -> io::Result<File> {
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(self.path.join(name))
    }

    /// A new folder `name`; not opened.
    pub(crate) fn create_folder(&self, name: &OsStr) -> io::Result<()> {
        std::fs::create_dir(self.path.join(name))
    }

    /// A new symlink `name`, pointing where the symlink `original` of `from` does (a link to a
    /// folder as one; creating links takes Developer Mode or an administrator).
    pub(crate) fn copy_link(&self, name: &OsStr, from: &Self, original: &OsStr) -> io::Result<()> {
        let original = from.path.join(original);
        let target = std::fs::read_link(&original)?;
        let link = self.path.join(name);
        if std::fs::metadata(&original).is_ok_and(|metadata| metadata.is_dir()) {
            std::os::windows::fs::symlink_dir(target, link)
        } else {
            std::os::windows::fs::symlink_file(target, link)
        }
    }

    /// Moves the entry `name` to `to` as `new_name`; `AlreadyExists` when something is there
    /// (looked at just before: Windows cannot refuse by itself).
    pub(crate) fn rename(&self, name: &OsStr, to: &Self, new_name: &OsStr) -> io::Result<()> {
        let target = to.path.join(new_name);
        if std::fs::symlink_metadata(&target).is_ok() {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        std::fs::rename(self.path.join(name), target)
    }

    /// Puts the file `name` in the place of `replaced`, in one step.
    pub(crate) fn replace(&self, name: &OsStr, replaced: &OsStr) -> io::Result<()> {
        std::fs::rename(self.path.join(name), self.path.join(replaced))
    }

    pub(crate) fn remove_file(&self, name: &OsStr) -> io::Result<()> {
        std::fs::remove_file(self.path.join(name))
    }

    /// Makes the changes to its entries durable: nothing to do, Windows flushes no folder (NTFS
    /// logs the changes to its entries itself).
    #[expect(
        clippy::unnecessary_wraps,
        clippy::unused_self,
        reason = "the same signature as where a folder is flushed and can fail"
    )]
    pub(crate) fn sync(&self) -> io::Result<()> {
        Ok(())
    }

    /// A path to the entry `name` for what takes nothing but a path: valid while the handle
    /// lives (the folder cannot move).
    #[expect(
        clippy::unnecessary_wraps,
        reason = "the same signature as where the path is asked for and can fail"
    )]
    pub(crate) fn path_to(&self, name: &OsStr) -> io::Result<PathBuf> {
        Ok(self.path.join(name))
    }

    /// Opens the folder at `path`, itself and not where a link there leads, and holds it so that
    /// it can be neither moved nor removed.
    fn hold(path: PathBuf, parent: Option<std::sync::Arc<HeldFolder>>) -> io::Result<Self> {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ,
            FILE_SHARE_WRITE,
        };

        let folder = std::fs::OpenOptions::new()
            .read(true)
            // Others may read and write it, never delete or rename it.
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            // A folder opens only with backup semantics; a link opens as itself.
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&path)?;
        let kind = folder.metadata()?.file_type();
        if kind.is_symlink() || !kind.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotADirectory,
                "not a folder (or a link to one)",
            ));
        }
        Ok(Self {
            path,
            held: std::sync::Arc::new(HeldFolder {
                _folder: folder,
                _parent: parent,
            }),
        })
    }

    fn regular_file(&self, name: &OsStr, options: &mut std::fs::OpenOptions) -> io::Result<File> {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;

        // The kind `FilesError::NotAFile` is mapped from.
        let not_a_file = || io::Error::new(io::ErrorKind::IsADirectory, "not a regular file");
        if !self.kind(name)?.is_file() {
            return Err(not_a_file());
        }
        // And on what was opened (a link opens as itself), in case it was replaced meanwhile.
        let file = options
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(self.path.join(name))?;
        if !file.metadata()?.is_file() {
            return Err(not_a_file());
        }
        Ok(file)
    }
}
