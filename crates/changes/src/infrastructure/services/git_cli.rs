use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use process::{
    BoundedCommand, BoundedCommandError, BoundedOutput, GIT_CONFIG_LISTING, GIT_CONFIG_PINS,
    undoing_repository_commands,
};
use shared::{AbsolutePath, TrustedRoots};

use crate::domain::model::opened_worktree::OpenedWorktree;
use crate::domain::types::changes_error::ChangesError;
use crate::infrastructure::services::git_reads::{GitReads, Refusal};

/// Runs the `git` CLI in a folder, bounded in time.
///
/// - `GIT_OPTIONAL_LOCKS=0`: `git status` does not take `index.lock` to refresh the index, so the
///   app never blocks a `git` the agents run at the same time.
/// - No stdin, no prompts, no pager, C locale, literal pathspecs, no repository overrides.
/// - `GIT_CONFIG_PINS`: the repository's fsmonitor command never runs, and a bare repository
///   committed inside a project is not taken for one.
/// - Each call runs in its own process group; past the timeout the whole group is killed.
///
/// Reads go through [`GitReads`], which says how much of what the repository names may run:
/// never its hooks, and unless the user trusts the folder that was opened neither its filter
/// drivers nor a fetch of missing objects. Only [`write`](Self::write), for what the user asked to change,
/// leaves all of that on.
pub(crate) struct GitCli {
    program: PathBuf,
    timeout: Duration,
    trusted: Arc<dyn TrustedRoots>,
}

impl GitCli {
    pub(crate) fn new(
        program: impl Into<PathBuf>,
        timeout: Duration,
        trusted: Arc<dyn TrustedRoots>,
    ) -> Self {
        Self {
            program: program.into(),
            timeout,
            trusted,
        }
    }

    /// Reads that need no object nor file content (folders, worktrees, branch names). Always
    /// restricted, without asking whether the folder is trusted: the trust rules list worktrees
    /// themselves.
    pub(crate) fn names(&self) -> GitReads<'_> {
        GitReads::always_restricted(self)
    }

    /// Reads of the commits of `worktree`'s repository, never of what is in them. Nothing is
    /// fetched, in a trusted folder either: a partial clone has every commit of its history, so one
    /// it lacks is not in it (a pull request's last commit, before a `git fetch`).
    pub(crate) fn commits(&self, worktree: &OpenedWorktree) -> GitReads<'_> {
        self.objects(worktree).without_fetching()
    }

    /// Reads of files in commits in `worktree`. Asks for trust: in a trusted folder
    /// an object missing from a partial clone is fetched.
    pub(crate) fn objects(&self, worktree: &OpenedWorktree) -> GitReads<'_> {
        match self.refusal(worktree) {
            None => GitReads::trusting(self),
            Some(refusal) => GitReads::restricted(self, Vec::new(), refusal),
        }
    }

    /// Reads that compare the files of `worktree` (`status`, `diff`), which go through filter
    /// drivers. Asks for trust, each time (it may have been revoked); an untrusted folder costs
    /// one more git call, to learn which drivers the repository names.
    pub(crate) fn contents(&self, worktree: &OpenedWorktree) -> Result<GitReads<'_>, ChangesError> {
        let Some(refusal) = self.refusal(worktree) else {
            return Ok(GitReads::trusting(self));
        };
        let listing = self.names().run_ok(worktree.root(), &GIT_CONFIG_LISTING)?;
        Ok(GitReads::restricted(
            self,
            undoing_repository_commands(&listing),
            refusal,
        ))
    }

    /// Why a read of `worktree` is restricted; `None` when it has the user's trust: the
    /// worktree's own, else the one of the folder opened in it, else the one of the folder
    /// opened in another worktree of the repository, unless this one is in a project the user
    /// has not trusted. A folder lends its trust only to its own repository (the config it
    /// trusts is the one that runs), which costs one git call.
    fn refusal(&self, worktree: &OpenedWorktree) -> Option<Refusal> {
        let trusts = |folder: Option<&Path>| folder.is_some_and(|f| self.trusted.trusts(f));
        if self.trusted.trusts(worktree.root()) {
            return None;
        }
        if trusts(worktree.folder_inside()) && self.is_in_its_repository(worktree) {
            return None;
        }
        if trusts(worktree.folder_beside()) && self.is_in_its_repository(worktree) {
            let own_project = std::iter::once(worktree.root())
                .chain(worktree.folder_inside())
                .any(|folder| self.trusted.distrusts(folder));
            return own_project.then(|| Refusal::OwnProject(worktree.root().to_path_buf()));
        }
        Some(Refusal::Untrusted)
    }

    /// Whether git, run at the root of `worktree`, works on the repository of the folders it was
    /// opened from: a root can be elsewhere (`core.worktree`), or another repository by now.
    fn is_in_its_repository(&self, worktree: &OpenedWorktree) -> bool {
        self.names()
            .run_ok(
                worktree.root(),
                &["rev-parse", "--path-format=absolute", "--git-common-dir"],
            )
            .is_ok_and(|output| {
                let repository = String::from_utf8_lossy(&output);
                worktree.is_of_repository(&canonical(Path::new(repository.trim_end())))
            })
    }

    /// Runs `git <args>` for a change the user asked for: the repository's hooks, filters and
    /// fetches are part of it. Any exit code but 0 is `GitFailed`.
    pub(crate) fn write<S: AsRef<OsStr>>(
        &self,
        directory: &Path,
        args: &[S],
    ) -> Result<Vec<u8>, ChangesError> {
        let output = self.run(directory, args, |_| {})?;
        if output.status.success() {
            Ok(output.stdout)
        } else {
            Err(failed(&subcommand(args), &describe(&output)))
        }
    }

    /// Runs `git <args>` in `directory`, changed by `restrict`, and returns its output whatever
    /// its exit code.
    pub(super) fn run<S: AsRef<OsStr>>(
        &self,
        directory: &Path,
        args: &[S],
        restrict: impl FnOnce(&mut BoundedCommand),
    ) -> Result<BoundedOutput, ChangesError> {
        let mut git = BoundedCommand::new(&self.program, self.timeout);
        git.args([
            "--no-pager",
            "--literal-pathspecs",
            "-c",
            "core.quotePath=false",
        ]);
        for (key, value) in GIT_CONFIG_PINS {
            git.arg("-c").arg(format!("{key}={value}"));
        }
        git.args(args)
            .current_dir(directory)
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("LC_ALL", "C")
            .without_git_repository_overrides();
        restrict(&mut git);
        git.run().map_err(|error| match error {
            BoundedCommandError::Start(error) => ChangesError::GitUnavailable(error.to_string()),
            BoundedCommandError::TimedOut(timeout) => ChangesError::GitTimedOut {
                command: subcommand(args),
                millis: timeout.as_millis(),
            },
            BoundedCommandError::Output(error) => failed(&subcommand(args), &error.to_string()),
        })
    }
}

/// `path` with symlinks resolved, or only normalized when it cannot be (a deleted worktree): git
/// on Windows prints `C:/a/b`, the key of that folder is `C:\\a\\b` (`AbsolutePath`).
pub(crate) fn canonical(path: &Path) -> PathBuf {
    dunce::canonicalize(path).unwrap_or_else(|_| {
        path.to_str()
            .and_then(|text| AbsolutePath::parse(text).ok())
            .map_or_else(|| path.to_path_buf(), AbsolutePath::into_path_buf)
    })
}

pub(crate) fn failed(command: &str, message: &str) -> ChangesError {
    ChangesError::GitFailed {
        command: command.to_owned(),
        message: message.to_owned(),
    }
}

/// stderr, or the exit status when git printed nothing.
pub(crate) fn describe(output: &BoundedOutput) -> String {
    let stderr = output.stderr_text();
    if stderr.is_empty() {
        format!("exited with {}", output.status)
    } else {
        stderr
    }
}

/// The git subcommand of `args` (`diff`), for messages; `git` when there is none.
pub(crate) fn subcommand<S: AsRef<OsStr>>(args: &[S]) -> String {
    args.iter()
        .map(|arg| arg.as_ref().to_os_string())
        .find(|arg| !arg.to_string_lossy().starts_with('-'))
        .map(OsString::into_string)
        .and_then(Result::ok)
        .unwrap_or_else(|| "git".to_owned())
}
