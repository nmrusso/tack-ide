use std::path::PathBuf;

/// The user's login shell: `$SHELL` when set, else the shell of the user's account
/// ([`account_shell`]). `None` when neither names one.
pub fn user_shell() -> Option<PathBuf> {
    std::env::var_os("SHELL")
        .filter(|shell| !shell.is_empty())
        .map(PathBuf::from)
        .or_else(account_shell)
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
