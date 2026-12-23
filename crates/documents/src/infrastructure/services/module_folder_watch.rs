use std::path::{Path, PathBuf};

use files::wiring::FileHandlers;
use files::{EntryKindView, FilesError, HoldRootCommand, LetGoRootCommand, ListDirectoryQuery};

use crate::application::ports::folder_watch::FolderWatch;
use crate::domain::types::document_error::DocumentError;

/// `FolderWatch` on the Files module's contract: the watch of the file tree, shared with it.
pub(crate) struct ModuleFolderWatch {
    files: FileHandlers,
}

impl ModuleFolderWatch {
    pub(crate) fn new(files: FileHandlers) -> Self {
        Self { files }
    }
}

impl FolderWatch for ModuleFolderWatch {
    fn hold(&self, folder: &Path) -> Result<PathBuf, DocumentError> {
        self.files
            .hold_root
            .handle(&HoldRootCommand {
                root: folder.to_path_buf(),
            })
            .map_err(|error| failed(folder, &error))
    }

    fn let_go(&self, root: &Path) {
        let command = LetGoRootCommand {
            root: root.to_path_buf(),
        };
        if let Err(error) = self.files.let_go_root.handle(command) {
            tracing::warn!(%error, "a followed folder was not let go");
        }
    }

    fn files_in(&self, root: &Path, folder: &Path) -> Result<Vec<PathBuf>, DocumentError> {
        let entries = self
            .files
            .list_directory
            .handle(ListDirectoryQuery {
                root: root.display().to_string(),
                path: folder.display().to_string(),
                show_hidden: true,
                show_ignored: false,
            })
            .map_err(|error| failed(folder, &error))?;
        Ok(entries
            .into_iter()
            .filter(|entry| !entry.symlink && entry.kind == EntryKindView::File)
            .map(|entry| entry.path.into())
            .collect())
    }
}

fn failed(folder: &Path, error: &FilesError) -> DocumentError {
    DocumentError::WatchFailed {
        folder: folder.display().to_string(),
        reason: error.to_string(),
    }
}
