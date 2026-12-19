use std::path::PathBuf;

/// The user's shell.
///
/// On Unix their login shell: `$SHELL` when set, else the shell of the user's account
/// ([`account_shell`]). `None` when neither names one.
///
/// Windows accounts name no shell, and a `$SHELL` there was left by a Unix-like tool (Git's
/// bash, MSYS2) with a path Windows cannot start: the shell is PowerShell 7 (`pwsh`) when it is
/// on the `PATH`, else Windows PowerShell (always installed), else the command interpreter
/// (`%ComSpec%`, `cmd.exe`).
#[cfg(unix)]
pub fn user_shell() -> Option<PathBuf> {
    std::env::var_os("SHELL")
        .filter(|shell| !shell.is_empty())
        .map(PathBuf::from)
        .or_else(account_shell)
}

/// See the Unix one.
#[cfg(windows)]
pub fn user_shell() -> Option<PathBuf> {
    use std::path::Path;

    use shared::FixedProcessEnvironment;

    // No variables: looked up on the app's own `PATH`, which on Windows is the user's.
    let pwsh = crate::resolve_on_path(Path::new("pwsh"), &FixedProcessEnvironment::new(Vec::new()));
    let system_root = std::env::var_os("SystemRoot").map(PathBuf::from);
    let windows_powershell = system_root
        .map(|root| root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"))
        .filter(|shell| shell.is_file());
    let command_interpreter = std::env::var_os("ComSpec")
        .map(PathBuf::from)
        .filter(|shell| shell.is_file());
    pwsh.ok()
        .or(windows_powershell)
        .or(command_interpreter)
        .or_else(|| Some(PathBuf::from("cmd.exe")))
}

/// The shell of the account this process runs as, as the system's user database has it
/// (`getpwuid`): `/etc/passwd` and whatever else the system reads on Linux, the directory
/// service on macOS (where `chsh` and System Settings change it). `None` when it names none.
#[cfg(unix)]
pub fn account_shell() -> Option<PathBuf> {
    nix::unistd::User::from_uid(nix::unistd::getuid())
        .inspect_err(|error| tracing::warn!(%error, "the user's account cannot be read"))
        .ok()
        .flatten()
        .map(|user| user.shell)
        .filter(|shell| shell.is_absolute())
}

/// Windows accounts name no shell.
#[cfg(not(unix))]
pub fn account_shell() -> Option<PathBuf> {
    None
}
