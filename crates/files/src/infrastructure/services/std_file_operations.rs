use std::ffi::OsStr;
use std::io;
use std::path::Path;

use crate::application::ports::file_operations::FileOperations;
use crate::domain::types::file_limits::MAX_COPY_DEPTH;
use crate::domain::types::files_error::FilesError;
use crate::infrastructure::mappers::io_error_mapper::PathIoError;
use crate::infrastructure::services::folder_handle::FolderHandle;
use crate::infrastructure::services::operation_step::OperationStep;
use crate::infrastructure::services::step_hook::StepHook;

/// `FileOperations` on the local disk: every step acts on entries of folders it holds open
/// (`FolderHandle`), and the `trash` crate (the freedesktop trash on Linux, `NSFileManager`'s
/// on macOS) deletes. Nothing here deletes for good.
#[derive(Default)]
pub(crate) struct StdFileOperations {
    steps: StepHook,
}

impl StdFileOperations {
    /// Its operations stop at `steps` (tests only).
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn with_step_hook(steps: StepHook) -> Self {
        Self { steps }
    }

    /// The folder holding `path`, open, and the name of `path` in it.
    fn folder_of<'a>(&self, path: &'a Path) -> Result<(FolderHandle, &'a OsStr), FilesError> {
        self.steps.reached(OperationStep::PathChecked);
        let opened = FolderHandle::holding(path)?;
        self.steps.reached(OperationStep::FolderOpened);
        Ok(opened)
    }

    /// The folders holding `from` and `to`, open, and their names in them.
    fn folders_of<'a>(
        &self,
        from: &'a Path,
        to: &'a Path,
    ) -> Result<[(FolderHandle, &'a OsStr); 2], FilesError> {
        self.steps.reached(OperationStep::PathChecked);
        let opened = [FolderHandle::holding(from)?, FolderHandle::holding(to)?];
        self.steps.reached(OperationStep::FolderOpened);
        Ok(opened)
    }

    /// Copies the entry `name` of `from` to the new entry `new_name` of `to`: files with their
    /// permissions, folders recursively (through their handles, at most `depth` deep), symlinks
    /// as symlinks (never followed, so a link cannot pull in anything from outside).
    fn copy_entry(
        &self,
        (from, name): (&FolderHandle, &OsStr),
        (to, new_name): (&FolderHandle, &OsStr),
        depth: usize,
    ) -> io::Result<()> {
        let kind = from.kind(name)?;
        if kind.is_symlink() {
            to.copy_link(new_name, from, name)
        } else if kind.is_dir() {
            let Some(depth) = depth.checked_sub(1) else {
                return Err(io::Error::other("its folders are nested too deep"));
            };
            to.create_folder(new_name)?;
            self.steps.reached(OperationStep::FolderCreated);
            let (from, to) = (from.folder(name)?, to.folder(new_name)?);
            for item in from.names()? {
                self.copy_entry((&from, &item), (&to, &item), depth)?;
            }
            Ok(())
        } else {
            let original = from.read_file(name)?;
            let copy = to.create_file(new_name)?;
            copy.set_permissions(original.metadata()?.permissions())?;
            io::copy(&mut &original, &mut &copy).map(|_bytes| ())
        }
    }
}

impl FileOperations for StdFileOperations {
    fn create_file(&self, path: &Path) -> Result<(), FilesError> {
        let (folder, name) = self.folder_of(path)?;
        folder
            .create_file(name)
            .map(|_file| ())
            .map_err(|error| FilesError::from(PathIoError::new(path, error)))
    }

    fn create_directory(&self, path: &Path) -> Result<(), FilesError> {
        let (folder, name) = self.folder_of(path)?;
        folder
            .create_folder(name)
            .map_err(|error| FilesError::from(PathIoError::new(path, error)))
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<(), FilesError> {
        let [(folder, name), (target, new_name)] = self.folders_of(from, to)?;
        folder
            .rename(name, &target, new_name)
            .map_err(|error| match error.kind() {
                io::ErrorKind::AlreadyExists => FilesError::AlreadyExists(to.display().to_string()),
                _ => PathIoError::new(from, error).into(),
            })
    }

    fn copy(&self, from: &Path, to: &Path) -> Result<(), FilesError> {
        if to.starts_with(from) {
            return Err(FilesError::MoveIntoItself {
                from: from.display().to_string(),
                into: to.display().to_string(),
            });
        }
        let [(folder, name), (target, new_name)] = self.folders_of(from, to)?;
        self.copy_entry((&folder, name), (&target, new_name), MAX_COPY_DEPTH)
            .map_err(|error| FilesError::from(PathIoError::new(from, error)))
    }

    fn trash(&self, path: &Path) -> Result<(), FilesError> {
        let refused = |reason: String| FilesError::Trash {
            path: path.display().to_string(),
            reason,
        };
        let (folder, name) = self.folder_of(path)?;
        let entry = folder.identity(name);
        // The `trash` crate takes only a path. It canonicalizes the parent alone (a symlink is
        // trashed as a link), which through the handle gives where the open folder is at that
        // moment; from there to its rename it works by path, the one window left.
        let entry_path = folder
            .path_to(name)
            .map_err(|error| refused(error.to_string()))?;
        to_trash(&entry_path).map_err(|error| refused(error.to_string()))?;
        if entry.is_some() && folder.identity(name) == entry {
            return Err(refused("its folder was replaced meanwhile".to_owned()));
        }
        Ok(())
    }
}

/// Moves `path` to the user's trash: the freedesktop trash on Linux.
#[cfg(not(target_os = "macos"))]
fn to_trash(path: &Path) -> Result<(), trash::Error> {
    trash::delete(path)
}

/// Moves `path` to the user's trash: on macOS through `NSFileManager` (`trashItemAtURL`), not
/// the crate's default, which asks Finder through AppleScript (an Automation permission prompt,
/// and Finder's sound). Finder's "Put Back" may then be missing; dragging it out restores it.
#[cfg(target_os = "macos")]
fn to_trash(path: &Path) -> Result<(), trash::Error> {
    use trash::macos::{DeleteMethod, TrashContextExtMacos};

    let mut context = trash::TrashContext::default();
    context.set_delete_method(DeleteMethod::NsFileManager);
    context.delete(path)
}
