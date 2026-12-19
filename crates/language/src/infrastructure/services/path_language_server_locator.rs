use std::path::{Path, PathBuf};
use std::sync::Arc;

use shared::ProcessEnvironment;

use crate::application::ports::language_server_locator::LanguageServerLocator;

/// `LanguageServerLocator` over a `PATH`-style search path (no process is started): the `PATH`
/// of a `ProcessEnvironment`, read at each lookup.
pub(crate) struct PathLanguageServerLocator {
    environment: Arc<dyn ProcessEnvironment>,
}

impl PathLanguageServerLocator {
    pub(crate) fn with_environment(environment: Arc<dyn ProcessEnvironment>) -> Self {
        Self { environment }
    }
}

impl LanguageServerLocator for PathLanguageServerLocator {
    fn locate(&self, program: &str) -> Option<PathBuf> {
        if program.is_empty() {
            return None;
        }
        if program.contains('/') {
            // A configured path: only an absolute one is meaningful (the app's cwd is not).
            let path = Path::new(program);
            return (path.is_absolute() && is_executable_file(path)).then(|| path.to_path_buf());
        }
        std::env::split_paths(&self.environment.path())
            // Relative entries (and the empty one, meaning ".") depend on the app's cwd: skipped.
            .filter(|dir| dir.is_absolute())
            .map(|dir| dir.join(program))
            .find(|candidate| is_executable_file(candidate))
    }
}

#[cfg(unix)]
fn is_executable_file(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

/// Windows has no executable bit: any file of that exact name.
#[cfg(not(unix))]
fn is_executable_file(path: &Path) -> bool {
    path.metadata().is_ok_and(|metadata| metadata.is_file())
}
