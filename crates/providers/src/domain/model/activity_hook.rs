use std::path::{Path, PathBuf};

use crate::domain::types::provider_error::ProviderError;
use crate::domain::types::provider_kind::ProviderKind;

/// How a session's CLI reports its activity to the app (TECHNICAL.md §3.5 Provider, Status):
/// its hooks run `program` (`tack-hook`), which writes each hook to the app's `socket`.
///
/// Its paths are absolute and valid UTF-8 (they end up in a JSON settings document, on a command
/// line and in the environment).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityHook {
    program: PathBuf,
    socket: PathBuf,
    run: HookRun,
    /// Where Claude's hook settings are written, to name the file on its command line
    /// (`--settings <file>`) instead of the JSON itself; `None`: the JSON is the argument.
    settings_file: Option<PathBuf>,
}

/// How Claude runs a hook's command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookRun {
    /// Through a shell, one command line (`command`): `sh` on Unix.
    Shell,
    /// Without a shell: `command` names the program and `args` its arguments (Claude Code
    /// 2.1.139 and later). Windows' default: there a shell command runs in Git Bash, or in
    /// PowerShell when Git Bash is missing, and no one quoting suits both.
    Exec,
}

impl HookRun {
    /// This platform's: `Exec` on Windows, `Shell` elsewhere.
    pub const fn native() -> Self {
        if cfg!(windows) {
            Self::Exec
        } else {
            Self::Shell
        }
    }
}

impl ActivityHook {
    /// The variable that tells `tack-hook` where the app's socket is.
    pub const SOCKET_ENV: &'static str = "TACK_HOOK_SOCKET";

    /// The hook program and the socket it writes to, both absolute.
    ///
    /// # Errors
    ///
    /// `InvalidHookPath` when a path is not absolute or not UTF-8.
    pub fn new(program: PathBuf, socket: PathBuf) -> Result<Self, ProviderError> {
        for path in [&program, &socket] {
            if !path.is_absolute() || path.to_str().is_none() {
                return Err(ProviderError::InvalidHookPath(path.display().to_string()));
            }
        }
        Ok(Self {
            program,
            socket,
            run: HookRun::native(),
            settings_file: None,
        })
    }

    /// The same hook, with Claude's hook settings handed over in `file` (written before each
    /// Claude launch): a command line then holds its path, never a `"`, so a batch file (npm's
    /// `claude.cmd` on Windows, which `cmd.exe` runs) can be started with it.
    ///
    /// # Errors
    ///
    /// `InvalidHookPath` when `file` is not absolute or not UTF-8.
    pub fn with_settings_file(self, file: PathBuf) -> Result<Self, ProviderError> {
        if !file.is_absolute() || file.to_str().is_none() {
            return Err(ProviderError::InvalidHookPath(file.display().to_string()));
        }
        Ok(Self {
            settings_file: Some(file),
            ..self
        })
    }

    /// Where Claude's hook settings are written, when they go through a file.
    pub fn settings_file(&self) -> Option<&Path> {
        self.settings_file.as_deref()
    }

    /// The same hook, run by Claude as `run` says rather than as this platform's default.
    #[must_use]
    pub fn run_as(self, run: HookRun) -> Self {
        Self { run, ..self }
    }

    /// How Claude runs it.
    pub fn run(&self) -> HookRun {
        self.run
    }

    pub fn program(&self) -> &Path {
        &self.program
    }

    pub fn socket(&self) -> &Path {
        &self.socket
    }

    /// The shell command a hook runs (`HookRun::Shell`): the program, single-quoted so any path
    /// survives a POSIX shell (`sh`, Git Bash: backslashes stay as they are), followed by the
    /// provider (`'/opt/app/tack-hook' claude`).
    pub fn command(&self, provider: ProviderKind) -> String {
        format!(
            "{} {}",
            single_quoted(&self.program.to_string_lossy()),
            provider.as_str()
        )
    }

    /// The program and its arguments, unquoted, for CLIs that run it without a shell (Codex's
    /// `notify`, Claude's `HookRun::Exec`): `["/opt/app/tack-hook", "codex"]`.
    pub fn argv(&self, provider: ProviderKind) -> [String; 2] {
        [
            self.program.to_string_lossy().into_owned(),
            provider.as_str().to_owned(),
        ]
    }

    /// `TACK_HOOK_SOCKET=<socket>`, for the CLI's environment (its hooks inherit it).
    pub fn env(&self) -> (String, String) {
        (
            Self::SOCKET_ENV.to_owned(),
            self.socket.to_string_lossy().into_owned(),
        )
    }
}

/// POSIX single quoting: `'` becomes `'\''`.
fn single_quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hook(program: &str) -> ActivityHook {
        ActivityHook::new(
            PathBuf::from(program),
            PathBuf::from("/run/user/1000/tack-ide/hooks.sock"),
        )
        .expect("valid hook")
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn the_command_runs_the_quoted_program_with_the_provider() {
        assert_eq!(
            hook("/opt/tack-ide/tack-hook").command(ProviderKind::Claude),
            "'/opt/tack-ide/tack-hook' claude"
        );
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn spaces_and_quotes_in_the_path_survive_the_shell() {
        assert_eq!(
            hook("/home/o'neil/my apps/tack-hook").command(ProviderKind::Claude),
            r"'/home/o'\''neil/my apps/tack-hook' claude"
        );
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn its_argv_is_the_unquoted_program_and_the_provider() {
        assert_eq!(
            hook("/home/o'neil/my apps/tack-hook").argv(ProviderKind::Codex),
            ["/home/o'neil/my apps/tack-hook", "codex"]
        );
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn the_socket_goes_in_the_environment() {
        assert_eq!(
            hook("/opt/tack-hook").env(),
            (
                "TACK_HOOK_SOCKET".to_owned(),
                "/run/user/1000/tack-ide/hooks.sock".to_owned()
            )
        );
    }

    #[test]
    fn backslashes_survive_single_quoting() {
        assert_eq!(
            single_quoted(r"C:\Program Files\Tack IDE\tack-hook.exe"),
            r"'C:\Program Files\Tack IDE\tack-hook.exe'"
        );
    }

    #[test]
    fn claude_runs_it_without_a_shell_on_windows_only() {
        assert_eq!(
            HookRun::native(),
            if cfg!(windows) {
                HookRun::Exec
            } else {
                HookRun::Shell
            }
        );
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn rejects_relative_paths() {
        assert_eq!(
            ActivityHook::new(PathBuf::from("tack-hook"), PathBuf::from("/run/h.sock")),
            Err(ProviderError::InvalidHookPath("tack-hook".to_owned()))
        );
        assert_eq!(
            ActivityHook::new(PathBuf::from("/opt/tack-hook"), PathBuf::from("h.sock")),
            Err(ProviderError::InvalidHookPath("h.sock".to_owned()))
        );
    }
}
