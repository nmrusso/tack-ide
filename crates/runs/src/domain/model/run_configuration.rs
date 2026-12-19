use std::path::Path;

use projects::ProjectId;
use sessions::SessionId;

use crate::domain::model::env_var::EnvVar;
use crate::domain::model::port_setting::PortSetting;
use crate::domain::model::relative_dir::RelativeDir;
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::model::url_pattern::UrlPattern;
use crate::domain::types::detected_run::DetectedRun;
use crate::domain::types::run_configuration_draft::RunConfigurationDraft;
use crate::domain::types::run_error::RunError;
use crate::domain::types::run_launch::RunLaunch;
use crate::domain::types::run_origin::RunOrigin;

/// How to run a project's program: a shell command, in a folder of the worktree, with extra
/// variables, maybe a port variable and a pattern for its URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunConfiguration {
    project_id: ProjectId,
    key: RunConfigurationKey,
    name: String,
    command: String,
    cwd: RelativeDir,
    env: Vec<EnvVar>,
    port: Option<PortSetting>,
    url_pattern: Option<UrlPattern>,
    origin: RunOrigin,
}

impl RunConfiguration {
    pub const MAX_NAME_LEN: usize = 100;
    pub const MAX_COMMAND_LEN: usize = 10_000;
    pub const MAX_ENV: usize = 100;
    /// The shell a run's command line goes through: `/bin/sh -c`; on Windows Windows PowerShell
    /// (installed on every Windows, and the terminals' shell family), which reads its
    /// arguments as a C program does, so the PTY passes the command whole and unchanged
    /// (`cmd.exe` would get it escaped the C way, which it does not read).
    #[cfg(not(windows))]
    pub const SHELL: &'static str = "/bin/sh";
    #[cfg(windows)]
    pub const SHELL: &'static str = "powershell.exe";
    /// What goes between [`SHELL`](Self::SHELL) and the command.
    #[cfg(not(windows))]
    pub const SHELL_ARGS: &'static [&'static str] = &["-c"];
    #[cfg(windows)]
    pub const SHELL_ARGS: &'static [&'static str] = &["-NoLogo", "-NoProfile", "-Command"];

    /// A configuration from what the user wrote (or loaded back): every rule checked.
    pub fn new(
        project_id: ProjectId,
        key: RunConfigurationKey,
        origin: RunOrigin,
        draft: RunConfigurationDraft,
    ) -> Result<Self, RunError> {
        let name = draft.name.trim().to_owned();
        if !Self::accepts_name(&[&name]) {
            return Err(RunError::InvalidConfiguration(format!(
                "the name must have 1 to {} characters",
                Self::MAX_NAME_LEN
            )));
        }
        let command = draft.command.trim().to_owned();
        if command.is_empty()
            || command.chars().count() > Self::MAX_COMMAND_LEN
            || command.contains('\0')
        {
            return Err(RunError::InvalidConfiguration(format!(
                "the command must have 1 to {} characters and no NUL",
                Self::MAX_COMMAND_LEN
            )));
        }
        if draft.env.len() > Self::MAX_ENV {
            return Err(RunError::InvalidConfiguration(format!(
                "at most {} variables",
                Self::MAX_ENV
            )));
        }
        let env = draft
            .env
            .iter()
            .map(|(name, value)| EnvVar::new(name, value))
            .collect::<Result<Vec<_>, _>>()?;
        let port = draft
            .port
            .map(|(var, default_port)| PortSetting::new(&var, default_port))
            .transpose()?;
        let url_pattern = draft
            .url_pattern
            .filter(|pattern| !pattern.trim().is_empty())
            .map(|pattern| UrlPattern::parse(&pattern))
            .transpose()?;
        Ok(Self {
            project_id,
            key,
            name,
            command,
            cwd: RelativeDir::parse(&draft.cwd)?,
            env,
            port,
            url_pattern,
            origin,
        })
    }

    /// Whether `parts`, joined, have the length of a name. Asked before joining them: a
    /// repository's names may be very long, and no more of them than a name has is read.
    pub fn accepts_name(parts: &[&str]) -> bool {
        let most = Self::MAX_NAME_LEN + 1;
        let length = parts
            .iter()
            .flat_map(|part| part.chars())
            .take(most)
            .count();
        (1..most).contains(&length)
    }

    /// A configuration found in the project's files.
    pub fn detected(project_id: ProjectId, detected: DetectedRun) -> Result<Self, RunError> {
        let key = RunConfigurationKey::parse(&detected.key)?;
        Self::new(
            project_id,
            key,
            RunOrigin::Detected(detected.kind),
            RunConfigurationDraft {
                name: detected.name,
                command: detected.command,
                cwd: detected.cwd,
                env: Vec::new(),
                port: detected.port,
                url_pattern: None,
            },
        )
    }

    /// What its terminal starts in `worktree` for `session_id`: the command through the shell,
    /// its variables, and the run's `port` in the port variable.
    pub fn launch(
        &self,
        worktree: &Path,
        session_id: SessionId,
        port: Option<u16>,
        (cols, rows): (u16, u16),
    ) -> RunLaunch {
        let mut env: Vec<(String, String)> = self
            .env
            .iter()
            .map(|var| (var.name().to_owned(), var.value().to_owned()))
            .collect();
        if let (Some(setting), Some(port)) = (&self.port, port) {
            env.retain(|(name, _)| name != setting.var());
            env.push((setting.var().to_owned(), port.to_string()));
        }
        RunLaunch {
            session_id,
            cwd: self.cwd.resolve(worktree),
            program: Self::SHELL.to_owned(),
            args: Self::SHELL_ARGS
                .iter()
                .map(|arg| (*arg).to_owned())
                .chain([self.command.clone()])
                .collect(),
            env,
            cols,
            rows,
        }
    }

    pub fn is_detected(&self) -> bool {
        matches!(self.origin, RunOrigin::Detected(_))
    }

    pub fn project_id(&self) -> ProjectId {
        self.project_id
    }

    pub fn key(&self) -> &RunConfigurationKey {
        &self.key
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn command(&self) -> &str {
        &self.command
    }

    pub fn cwd(&self) -> &RelativeDir {
        &self.cwd
    }

    pub fn env(&self) -> &[EnvVar] {
        &self.env
    }

    pub fn port(&self) -> Option<&PortSetting> {
        self.port.as_ref()
    }

    pub fn url_pattern(&self) -> Option<&UrlPattern> {
        self.url_pattern.as_ref()
    }

    pub fn origin(&self) -> RunOrigin {
        self.origin
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::types::detected_kind::DetectedKind;

    fn draft() -> RunConfigurationDraft {
        RunConfigurationDraft {
            name: " web ".to_owned(),
            command: "pnpm dev --port $PORT".to_owned(),
            cwd: "apps/web".to_owned(),
            env: vec![("NODE_ENV".to_owned(), "development".to_owned())],
            port: Some(("PORT".to_owned(), 5173)),
            url_pattern: Some(String::new()),
        }
    }

    fn configuration(draft: RunConfigurationDraft) -> Result<RunConfiguration, RunError> {
        RunConfiguration::new(
            ProjectId::new(),
            RunConfigurationKey::new_user_defined(),
            RunOrigin::UserDefined,
            draft,
        )
    }

    #[test]
    fn a_valid_draft_becomes_a_configuration() {
        let configuration = configuration(draft()).unwrap();
        assert_eq!(configuration.name(), "web");
        assert_eq!(configuration.cwd().as_str(), "apps/web");
        assert_eq!(configuration.port().unwrap().var(), "PORT");
        assert_eq!(configuration.url_pattern(), None, "a blank pattern is none");
        assert!(!configuration.is_detected());
    }

    #[test]
    fn its_rules_are_checked() {
        let broken = [
            RunConfigurationDraft {
                name: " ".to_owned(),
                ..draft()
            },
            RunConfigurationDraft {
                command: String::new(),
                ..draft()
            },
            RunConfigurationDraft {
                cwd: "../x".to_owned(),
                ..draft()
            },
            RunConfigurationDraft {
                env: vec![("A B".to_owned(), "1".to_owned())],
                ..draft()
            },
            RunConfigurationDraft {
                port: Some(("PORT".to_owned(), 0)),
                ..draft()
            },
            RunConfigurationDraft {
                url_pattern: Some("(".to_owned()),
                ..draft()
            },
        ];
        for draft in broken {
            assert!(configuration(draft.clone()).is_err(), "{draft:?}");
        }
    }

    #[test]
    fn the_parts_of_a_name_are_checked_together() {
        assert!(RunConfiguration::accepts_name(&["web", ": ", "dev"]));
        assert!(!RunConfiguration::accepts_name(&["", ""]));
        assert!(RunConfiguration::accepts_name(&["n", &"n".repeat(99)]));
        assert!(!RunConfiguration::accepts_name(&["n", &"n".repeat(100)]));
    }

    #[test]
    fn the_launch_runs_the_command_through_the_shell_with_the_port() {
        let configuration = configuration(RunConfigurationDraft {
            env: vec![
                ("PORT".to_owned(), "1".to_owned()),
                ("NODE_ENV".to_owned(), "development".to_owned()),
            ],
            ..draft()
        })
        .unwrap();
        let session = SessionId::new();

        let launch = configuration.launch(Path::new("/work/app"), session, Some(5174), (100, 30));

        if cfg!(windows) {
            assert_eq!(launch.program, "powershell.exe");
            assert_eq!(
                launch.args,
                ["-NoLogo", "-NoProfile", "-Command", "pnpm dev --port $PORT"]
            );
        } else {
            assert_eq!(launch.program, "/bin/sh");
            assert_eq!(launch.args, ["-c", "pnpm dev --port $PORT"]);
        }
        assert_eq!(launch.cwd, Path::new("/work/app/apps/web"));
        assert_eq!(
            launch.env,
            [
                ("NODE_ENV".to_owned(), "development".to_owned()),
                ("PORT".to_owned(), "5174".to_owned())
            ]
        );
        assert_eq!(
            (launch.session_id, launch.cols, launch.rows),
            (session, 100, 30)
        );
    }

    #[test]
    fn a_detected_run_becomes_a_detected_configuration() {
        let configuration = RunConfiguration::detected(
            ProjectId::new(),
            DetectedRun {
                kind: DetectedKind::PackageScript,
                key: "package:dev".to_owned(),
                name: "dev".to_owned(),
                command: "pnpm run dev".to_owned(),
                cwd: String::new(),
                port: None,
            },
        )
        .unwrap();
        assert!(configuration.is_detected());
        assert_eq!(configuration.key().as_str(), "package:dev");
    }
}
