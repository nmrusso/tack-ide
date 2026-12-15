use crate::application::ports::shell_preference::ShellPreference;

/// `ShellPreference` with no shell chosen: plain terminals run the PTY host's default shell
/// (terminals built without the Settings module: the tests' real PTYs).
pub(crate) struct NoShellPreference;

impl ShellPreference for NoShellPreference {
    fn shell(&self) -> Option<String> {
        None
    }
}
