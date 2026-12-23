use std::path::Path;
use std::sync::Arc;

use files::SystemRevealer;

use crate::application::ports::document_desktop::DocumentDesktop;
use crate::domain::types::document_error::DocumentError;

/// `DocumentDesktop` of this system: the desktop's opener without the AppImage's environment on
/// Linux (`process::open_with_desktop`), the system's own call on macOS and Windows; the file
/// manager through the Files module's revealer.
pub(crate) struct SystemDocumentDesktop {
    revealer: Arc<dyn SystemRevealer>,
}

impl SystemDocumentDesktop {
    pub(crate) fn new(revealer: Arc<dyn SystemRevealer>) -> Self {
        Self { revealer }
    }
}

impl DocumentDesktop for SystemDocumentDesktop {
    fn open(&self, path: &Path) -> Result<(), DocumentError> {
        #[cfg(not(any(target_os = "macos", windows)))]
        let opened = process::open_with_desktop(path);
        #[cfg(any(target_os = "macos", windows))]
        let opened = tauri_plugin_opener::open_path(path, None::<&str>);
        opened.map_err(|error| DocumentError::OpenFailed {
            path: path.display().to_string(),
            reason: error.to_string(),
        })
    }

    fn reveal(&self, path: &Path) -> Result<(), DocumentError> {
        self.revealer
            .reveal(path)
            .map_err(|error| DocumentError::RevealFailed {
                path: path.display().to_string(),
                reason: error.to_string(),
            })
    }
}
