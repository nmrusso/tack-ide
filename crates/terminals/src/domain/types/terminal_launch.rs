/// What a terminal runs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum TerminalLaunch {
    /// The user's login shell (`$SHELL`, `/bin/sh` when unset; PowerShell on Windows), resolved
    /// by the PTY host; the
    /// shell chosen in Settings takes its place at spawn (`with_chosen_shell`).
    #[default]
    DefaultShell,
    /// A given program with its arguments, and `env` set on top of the terminal's base
    /// environment (e.g. what a provider needs to run a session).
    Program {
        program: String,
        args: Vec<String>,
        env: Vec<(String, String)>,
    },
}

impl TerminalLaunch {
    /// The launch with the user's chosen shell, if any, standing for the default one: a
    /// `DefaultShell` launch runs `shell` (no arguments); anything else is unchanged.
    #[must_use]
    pub fn with_chosen_shell(self, shell: Option<String>) -> Self {
        match (self, shell) {
            (Self::DefaultShell, Some(program)) => Self::Program {
                program,
                args: Vec::new(),
                env: Vec::new(),
            },
            (launch, _) => launch,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chosen_shell_stands_for_the_default_one_only() {
        assert_eq!(
            TerminalLaunch::DefaultShell.with_chosen_shell(Some("/bin/zsh".to_owned())),
            TerminalLaunch::Program {
                program: "/bin/zsh".to_owned(),
                args: Vec::new(),
                env: Vec::new(),
            }
        );
        assert_eq!(
            TerminalLaunch::DefaultShell.with_chosen_shell(None),
            TerminalLaunch::DefaultShell
        );
        let program = TerminalLaunch::Program {
            program: "claude".to_owned(),
            args: vec!["--resume".to_owned()],
            env: Vec::new(),
        };
        assert_eq!(
            program
                .clone()
                .with_chosen_shell(Some("/bin/zsh".to_owned())),
            program
        );
    }
}
