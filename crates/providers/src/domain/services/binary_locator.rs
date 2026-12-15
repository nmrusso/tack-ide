use std::path::{Path, PathBuf};

use crate::domain::types::version_probe_error::VersionProbeError;

/// Port: finds executables and asks them their version.
pub trait BinaryLocator: Send + Sync {
    /// The executable named `program` on the search path (`PATH`), if any. Cheap: no process
    /// is started.
    fn locate(&self, program: &str) -> Option<PathBuf>;

    /// The first line `binary --version` prints. Blocking, but bounded by a timeout: a binary
    /// that does not answer in time is killed (with everything it started) and reported as
    /// `TimedOut`.
    ///
    /// # Errors
    ///
    /// `TimedOut` past the timeout; a `VersionProbeError` when the binary cannot run or prints no
    /// version.
    fn version(&self, binary: &Path) -> Result<String, VersionProbeError>;
}
