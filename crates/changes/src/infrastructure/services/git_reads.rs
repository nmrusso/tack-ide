use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use process::{BoundedCommand, BoundedOutput};

use crate::domain::types::changes_error::ChangesError;
use crate::infrastructure::services::git_cli::{GitCli, describe, failed, subcommand};

/// The read-only git calls of one answer, with what the repository names that may run in them.
/// `GitCli` decides it once per answer, so a revoked trust holds from the next one.
///
/// - The repository's hooks never run.
/// - In a folder the user does not trust (restricted), neither do the filter drivers of the
///   repository's own config (`undo` takes them out; the user's own keep working), and nothing
///   is fetched: an object missing from a partial clone is `NeedsTrust` (`WorktreeNotTrusted`
///   when only the worktree's own project withholds it). Its submodules
///   have a config of their own, so their files are not compared
///   ([`comparing`](Self::comparing)).
pub(crate) struct GitReads<'a> {
    git: &'a GitCli,
    /// The config that takes the repository's commands out; `None` in a trusted folder.
    undo: Option<Vec<(OsString, OsString)>>,
    /// What the user could trust to lift the restriction; `None` when nothing would.
    refusal: Option<Refusal>,
    /// Whether an object missing from a partial clone may be fetched (never in a restricted read).
    fetches: bool,
}

/// Why the user's trust does not cover a read.
#[derive(Debug)]
pub(super) enum Refusal {
    /// The folder opened is not trusted.
    Untrusted,
    /// The folder opened is, but the worktree at this root is in another project, which is not.
    OwnProject(PathBuf),
}

impl<'a> GitReads<'a> {
    pub(super) fn trusting(git: &'a GitCli) -> Self {
        Self {
            git,
            undo: None,
            refusal: None,
            fetches: true,
        }
    }

    /// The same, of what is here only, in a trusted folder too.
    pub(super) fn without_fetching(self) -> Self {
        Self {
            fetches: false,
            ..self
        }
    }

    /// Restricted whatever the user trusts.
    pub(super) fn always_restricted(git: &'a GitCli) -> Self {
        Self {
            git,
            undo: Some(Vec::new()),
            refusal: None,
            fetches: false,
        }
    }

    /// Restricted because of `refusal`.
    pub(super) fn restricted(
        git: &'a GitCli,
        undo: Vec<(OsString, OsString)>,
        refusal: Refusal,
    ) -> Self {
        Self {
            git,
            undo: Some(undo),
            refusal: Some(refusal),
            fetches: false,
        }
    }

    /// Runs `git <args>` in `directory` and returns its output whatever its exit code.
    pub(crate) fn run<S: AsRef<OsStr>>(
        &self,
        directory: &Path,
        args: &[S],
    ) -> Result<BoundedOutput, ChangesError> {
        self.git.run(directory, args, |git| self.restrict(git))
    }

    /// Runs `git <args>` and returns its stdout; any exit code but 0 is `GitFailed`.
    pub(crate) fn run_ok<S: AsRef<OsStr>>(
        &self,
        directory: &Path,
        args: &[S],
    ) -> Result<Vec<u8>, ChangesError> {
        let output = self.run(directory, args)?;
        if output.status.success() {
            Ok(output.stdout)
        } else {
            Err(self.failure(&subcommand(args), &output))
        }
    }

    /// `command` (`status`, `diff`) with its `options`. In an untrusted folder a submodule
    /// counts as changed only when another commit of it is checked out: comparing its files
    /// runs git in it, on the drivers its own config names.
    pub(crate) fn comparing<'s>(&self, command: &'s str, options: &[&'s str]) -> Vec<&'s str> {
        let mut args = vec![command];
        if self.undo.is_some() {
            args.push("--ignore-submodules=dirty");
        }
        args.extend(options);
        args
    }

    /// The bytes of `object`, a blob that a tree of this repository names. When a read that may not
    /// fetch fails on it because it is not here, that is said as a refused fetch: git 2.56 says
    /// only "bad file" then, with no word of the fetch it did not make.
    pub(crate) fn blob(&self, directory: &Path, object: &str) -> Result<Vec<u8>, ChangesError> {
        let output = self.run(directory, &["cat-file", "blob", "--end-of-options", object])?;
        if output.status.success() {
            return Ok(output.stdout);
        }
        let reason = describe(&output);
        if !self.fetches
            && !is_refused_fetch(&reason)
            && self.is_partial_clone(directory)
            && !self.has(directory, object)
        {
            return Err(self.refused("cat-file", &format!("{reason}\n{LAZY_FETCH_DISABLED}")));
        }
        Err(self.failure("cat-file", &output))
    }

    /// Why `git <command>` failed: `NeedsTrust` or `WorktreeNotTrusted` only when it was refused
    /// a fetch because the user's trust does not cover it.
    pub(crate) fn failure(&self, command: &str, output: &BoundedOutput) -> ChangesError {
        let reason = describe(output);
        if is_refused_fetch(&reason) {
            self.refused(command, &reason)
        } else {
            failed(command, &reason)
        }
    }

    /// A fetch `git <command>` was refused, said as what the user could trust to lift it.
    fn refused(&self, command: &str, reason: &str) -> ChangesError {
        match &self.refusal {
            Some(Refusal::Untrusted) => ChangesError::NeedsTrust {
                command: command.to_owned(),
            },
            Some(Refusal::OwnProject(root)) => {
                ChangesError::WorktreeNotTrusted(root.display().to_string())
            }
            None => failed(command, reason),
        }
    }

    /// Whether the repository is a partial clone (objects may be missing on purpose).
    fn is_partial_clone(&self, directory: &Path) -> bool {
        self.run(directory, &["config", "--get", "extensions.partialClone"])
            .is_ok_and(|output| output.status.success() && !output.stdout.is_empty())
    }

    /// Whether `object` is here (nothing is fetched to tell).
    fn has(&self, directory: &Path, object: &str) -> bool {
        self.run(directory, &["cat-file", "-e", "--end-of-options", object])
            .is_ok_and(|output| output.status.success())
    }

    fn restrict(&self, git: &mut BoundedCommand) {
        match &self.undo {
            Some(undo) => git.with_restricted_git(undo),
            None => git.without_git_hooks(),
        };
        if !self.fetches {
            git.without_git_fetches();
        }
    }
}

/// Whether a read failed for an object that is not here and that it may not fetch.
pub(super) fn lacks_an_object(error: &ChangesError) -> bool {
    match error {
        ChangesError::NeedsTrust { .. } | ChangesError::WorktreeNotTrusted(_) => true,
        ChangesError::GitFailed { message, .. } => is_refused_fetch(message),
        _ => false,
    }
}

/// What git says when lazy fetches are off; added to a missing object's failure when git does not
/// say it itself.
const LAZY_FETCH_DISABLED: &str =
    "warning: lazy fetching disabled; some objects may not be available";

/// Whether git (C locale) says it needed to fetch an object and could not: its transport is not
/// allowed or, on newer versions, lazy fetches are off.
fn is_refused_fetch(stderr: &str) -> bool {
    stderr.lines().any(|line| {
        line.starts_with("warning: lazy fetching disabled")
            || (line.starts_with("fatal: transport '") && line.ends_with("' not allowed"))
    })
}
