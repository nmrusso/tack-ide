use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use shared::ProcessEnvironment;

use crate::resolve_error::ResolveError;

/// The program to start for `program`:
///
/// - a path (`/usr/bin/git`, `./tool`) is used as is;
/// - a bare name is the first executable file of that name in an absolute folder of the `PATH`
///   of `environment`, read now (relative entries depend on the app's cwd and are skipped). An
///   environment without a `PATH` variable (not known yet when it has no variables at all)
///   searches the app's own `PATH` instead; an empty one searches nothing.
///
/// # Errors
///
/// [`ResolveError::NotUtf8`] when `program` is not valid UTF-8, [`ResolveError::NotFound`] when
/// no folder of the search path holds it.
pub fn resolve_on_path(
    program: &Path,
    environment: &dyn ProcessEnvironment,
) -> Result<PathBuf, ResolveError> {
    let Some(name) = program.to_str() else {
        return Err(ResolveError::NotUtf8(program.to_path_buf()));
    };
    if program.components().count() > 1 {
        return Ok(program.to_path_buf());
    }
    let variables = environment.variables();
    let search = match variables.iter().rev().find(|(name, _)| name == "PATH") {
        Some((_, path)) => OsString::from(path),
        None => env::var_os("PATH").unwrap_or_default(),
    };
    env::split_paths(&search)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(program))
        .find(|candidate| is_executable_file(candidate))
        .ok_or_else(|| ResolveError::NotFound(name.to_owned()))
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
