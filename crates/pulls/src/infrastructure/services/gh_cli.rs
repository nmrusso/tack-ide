use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::sync::Arc;
use std::time::Duration;

use process::{BoundedCommand, BoundedCommandError, ResolveError, resolve_on_path};
use shared::ProcessEnvironment;

/// Runs the user's `gh` CLI in a worktree, non-interactive and bounded in time.
///
/// - `gh` is looked up on the `PATH` of the user's login environment at each call (a desktop
///   launch may lack `~/.local/bin`; the app's own when it has none), unless the program is a
///   path.
/// - Its own login (`gh auth`) is used: the app never reads nor stores a token.
/// - No stdin, no prompts, no pager, no colors, no update notices, no repository overrides.
/// - The git it runs only reads the remotes and the config, in a trusted folder or not: it is
///   restricted (`process::restricted_git_variables`): no hook, no transport. No file is compared,
///   so no filter driver is looked for.
/// - Each call runs in its own process group; past the timeout the whole group is killed.
pub(crate) struct GhCli {
    program: PathBuf,
    environment: Arc<dyn ProcessEnvironment>,
    timeout: Duration,
}

/// Where `gh` looks for the repository.
#[derive(Debug, Clone, Copy)]
pub(crate) enum GhFolder<'a> {
    Worktree(&'a Path),
    /// A repository's git dir, named to git (it takes none it only happens to be in): for a
    /// worktree that is gone.
    GitDir(&'a Path),
}

/// How a `gh` call ended.
pub(crate) enum GhRun {
    /// It ran to its end (whatever its exit code).
    Finished(GhOutput),
    /// There is no `gh` to run.
    Missing,
    /// It could not start, or did not finish in time.
    Failed(String),
}

pub(crate) struct GhOutput {
    pub(crate) status: ExitStatus,
    pub(crate) stdout: Vec<u8>,
    pub(crate) stderr: String,
}

impl GhCli {
    pub(crate) fn new(
        program: impl Into<PathBuf>,
        environment: Arc<dyn ProcessEnvironment>,
        timeout: Duration,
    ) -> Self {
        Self {
            program: program.into(),
            environment,
            timeout,
        }
    }

    /// Runs `gh <args>` in `folder`.
    pub(crate) fn run(&self, folder: GhFolder<'_>, args: &[&str]) -> GhRun {
        let program = match resolve_on_path(&self.program, self.environment.as_ref()) {
            Ok(program) => program,
            Err(ResolveError::NotFound(_)) => return GhRun::Missing,
            Err(error @ ResolveError::NotUtf8(_)) => return GhRun::Failed(error.to_string()),
        };
        let path = self.environment.path();
        let (GhFolder::Worktree(directory) | GhFolder::GitDir(directory)) = folder;
        let mut gh = BoundedCommand::new(&program, self.timeout);
        gh.args(args)
            .current_dir(directory)
            .env("GH_PROMPT_DISABLED", "1")
            .env("GH_NO_UPDATE_NOTIFIER", "1")
            .env("GH_NO_EXTENSION_UPDATE_NOTIFIER", "1")
            .env("GH_PAGER", "cat")
            .env("NO_COLOR", "1")
            .env("CLICOLOR", "0")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env_remove("GH_REPO")
            .without_git_repository_overrides()
            .with_restricted_git(&[]);
        if let GhFolder::GitDir(git_dir) = folder {
            gh.env("GIT_DIR", git_dir);
        }
        if !path.is_empty() {
            gh.env("PATH", &path);
        }
        match gh.run() {
            Ok(output) => GhRun::Finished(GhOutput {
                stderr: output.stderr_text(),
                status: output.status,
                stdout: output.stdout,
            }),
            Err(BoundedCommandError::Start(error)) if error.kind() == io::ErrorKind::NotFound => {
                GhRun::Missing
            }
            Err(BoundedCommandError::Start(error)) => {
                GhRun::Failed(format!("cannot run gh: {error}"))
            }
            Err(BoundedCommandError::TimedOut(timeout)) => GhRun::Failed(timed_out(args, timeout)),
            Err(BoundedCommandError::Output(error)) => {
                GhRun::Failed(format!("cannot read gh's output: {error}"))
            }
        }
    }
}

fn timed_out(args: &[&str], timeout: Duration) -> String {
    let command: Vec<&str> = args.iter().copied().take(2).collect();
    format!(
        "`gh {}` did not finish within {} ms",
        command.join(" "),
        timeout.as_millis()
    )
}
