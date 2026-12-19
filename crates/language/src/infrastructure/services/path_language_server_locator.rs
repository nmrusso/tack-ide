use std::path::{Path, PathBuf};
use std::sync::Arc;

use process::resolve_on_path;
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
        let path = Path::new(program);
        if path.components().count() > 1 {
            // A configured path: only an absolute one is meaningful (the app's cwd is not).
            return (path.is_absolute() && is_executable_file(path)).then(|| path.to_path_buf());
        }
        // Relative entries of the search path (and the empty one, meaning ".") depend on the
        // app's cwd: skipped. On Windows, `PATHEXT` names it (`typescript-language-server.cmd`).
        resolve_on_path(path, self.environment.as_ref()).ok()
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
