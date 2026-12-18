use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::application::ports::system_revealer::SystemRevealer;
use crate::domain::types::files_error::FilesError;

/// `SystemRevealer` for macOS: `open -R <path>` selects the entry in a Finder window (a folder
/// too, inside its parent). `open` hands the request to Launch Services and returns: it does not
/// wait for Finder.
#[derive(Debug)]
pub(crate) struct FinderSystemRevealer {
    /// The `open` program (`/usr/bin/open`; a fake in tests).
    open: PathBuf,
}

impl FinderSystemRevealer {
    #[cfg(target_os = "macos")]
    pub(crate) fn new() -> Self {
        Self {
            open: PathBuf::from("/usr/bin/open"),
        }
    }

    /// With `open` as the program (tests: a script that records what it is asked).
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn with_program(open: PathBuf) -> Self {
        Self { open }
    }
}

impl SystemRevealer for FinderSystemRevealer {
    fn reveal(&self, path: &Path) -> Result<(), FilesError> {
        let refused = |reason: String| FilesError::Reveal {
            path: path.display().to_string(),
            reason,
        };
        // Always an absolute path (the guard resolved it): `open` cannot read it as an option.
        let output = Command::new(&self.open)
            .arg("-R")
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|error| refused(error.to_string()))?;
        if output.status.success() {
            return Ok(());
        }
        let said = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        Err(refused(if said.is_empty() {
            output.status.to_string()
        } else {
            said
        }))
    }
}
