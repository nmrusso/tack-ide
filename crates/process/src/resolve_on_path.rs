use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use shared::{ProcessEnvironment, variable_value};

use crate::resolve_error::ResolveError;

/// What `PATHEXT` is on a Windows that does not set it.
const DEFAULT_PATHEXT: &str = ".COM;.EXE;.BAT;.CMD";

/// The extensions of programs the app can start itself on Windows: executables, and batch files
/// (`std::process::Command` runs those through `cmd.exe`, escaping each argument for it). A
/// PowerShell script (`.ps1`) or a Windows Script Host file (`.vbs`, `.js`) needs an interpreter
/// the app does not pick: never a program, even when `PATHEXT` lists it.
const STARTABLE_EXTENSIONS: [&str; 4] = [".com", ".exe", ".bat", ".cmd"];

/// The program to start for `program`:
///
/// - a path (`/usr/bin/git`, `./tool`, `C:\tools\gh.exe`) is used as is;
/// - a bare name is the first program of that name in an absolute folder of the `PATH` of
///   `environment`, read now (relative entries depend on the app's cwd and are skipped). An
///   environment without a `PATH` variable (not known yet when it has no variables at all)
///   searches the app's own `PATH` instead; an empty one searches nothing.
///
/// A program is an executable file on Unix. On Windows, where files have no executable bit and
/// `PATH` is usually spelled `Path`, it is a file whose extension is one of
/// [`windows_program_extensions`] (of the environment's `PATHEXT`, else the app's): `claude` is
/// `claude.exe` or `claude.cmd` (npm's shim), never the extensionless shell script npm puts
/// beside them. A name with such an extension already (`git.exe`) is looked up as is.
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
    let search = match variable_value(&variables, "PATH") {
        Some(path) => OsString::from(path),
        None => env::var_os("PATH").unwrap_or_default(),
    };
    let names = program_file_names(name, &variables);
    env::split_paths(&search)
        .filter(|dir| dir.is_absolute())
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|candidate| is_program_file(candidate))
        .ok_or_else(|| ResolveError::NotFound(name.to_owned()))
}

/// The extensions of the programs the app may start on Windows, in the order `pathext` (a
/// `PATHEXT` value: `.COM;.EXE;.BAT;.CMD;…`) lists them, lowercase: those of
/// [`STARTABLE_EXTENSIONS`] it names. Without a `PATHEXT`, or one that names none of them,
/// Windows' own default order (`.com`, `.exe`, `.bat`, `.cmd`).
pub fn windows_program_extensions(pathext: Option<&str>) -> Vec<String> {
    let listed: Vec<String> = pathext
        .unwrap_or(DEFAULT_PATHEXT)
        .split(';')
        .map(|extension| extension.trim().to_ascii_lowercase())
        .filter(|extension| STARTABLE_EXTENSIONS.contains(&extension.as_str()))
        .fold(Vec::new(), |mut unique, extension| {
            if !unique.contains(&extension) {
                unique.push(extension);
            }
            unique
        });
    if listed.is_empty() {
        STARTABLE_EXTENSIONS.map(str::to_owned).to_vec()
    } else {
        listed
    }
}

/// The file names `name` may have in a folder of the search path: itself on Unix; on Windows,
/// itself when it ends with a program extension, else itself with each one appended.
fn program_file_names(name: &str, variables: &[(String, String)]) -> Vec<String> {
    if cfg!(windows) {
        let pathext = variable_value(variables, "PATHEXT")
            .map(str::to_owned)
            .or_else(|| env::var("PATHEXT").ok());
        let extensions = windows_program_extensions(pathext.as_deref());
        let lowercase = name.to_ascii_lowercase();
        if extensions
            .iter()
            .any(|extension| lowercase.ends_with(extension.as_str()))
        {
            vec![name.to_owned()]
        } else {
            extensions
                .iter()
                .map(|extension| format!("{name}{extension}"))
                .collect()
        }
    } else {
        vec![name.to_owned()]
    }
}

#[cfg(unix)]
fn is_program_file(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

/// Windows has no executable bit: the name decided it is a program ([`program_file_names`]).
/// An app execution alias (`%LOCALAPPDATA%\Microsoft\WindowsApps\pwsh.exe`, a Store app's)
/// cannot be opened, only started: its own entry is enough.
#[cfg(not(unix))]
fn is_program_file(path: &Path) -> bool {
    path.metadata()
        .or_else(|_| path.symlink_metadata())
        .is_ok_and(|metadata| metadata.is_file())
}
