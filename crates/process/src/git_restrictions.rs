use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::Path;
use std::time::Duration;

use shared::ProcessEnvironment;

use crate::bounded_command::BoundedCommand;
use crate::bounded_command_error::BoundedCommandError;
use crate::bounded_output::BoundedOutput;
use crate::git_config_pins::{GIT_CONFIG_PINS, git_config_variables};
use crate::resolve_error::ResolveError;
use crate::resolve_on_path::resolve_on_path;
use crate::submodule_ignores::gitmodules_ignores;

/// `core.hooksPath` naming no folder: no hook of the repository's runs.
pub(crate) const NO_HOOKS: (&str, &str) = ("core.hooksPath", "/dev/null");

/// No transport, so an object a partial clone lacks is not fetched. The first is enough; git does not
/// even try with the second, from 2.45 on.
pub(crate) const NO_FETCH: [(&str, &str); 2] =
    [("GIT_ALLOW_PROTOCOL", ""), ("GIT_NO_LAZY_FETCH", "1")];

/// The arguments of the git call [`undoing_repository_commands`] reads.
pub const GIT_CONFIG_LISTING: [&str; 4] = ["config", "--show-scope", "--null", "--list"];

/// The variables that restrict any git started under a process, for reads in a folder the user
/// does not trust (or that need nothing more): over the config `inherited` already holds (see
/// [`git_config_pin_variables`](crate::git_config_pin_variables)), the pins, no hook, the
/// commands `undo` takes out, and no transport at all, whatever `protocol.*` says. So neither
/// the commands a remote names (its upload-pack, `core.sshCommand`, a credential helper) nor
/// the network is used; reading an object a partial clone lacks fails.
///
/// A submodule's files are not compared (git would do it on the submodule's own config) and a
/// `log` shows no signature, so it runs no program to check them.
///
/// `submodule.<name>.ignore` in `.gitmodules`, which is not in the config listing, makes git
/// compare that submodule's files all the same: [`repository_commands_undone`] undoes it, and a
/// caller that writes the git command itself passes `--ignore-submodules=dirty`, which always
/// wins.
pub fn restricted_git_variables(
    undo: &[(OsString, OsString)],
    inherited: impl Fn(&str) -> Option<OsString>,
) -> Vec<(String, OsString)> {
    let fixed = GIT_CONFIG_PINS
        .into_iter()
        .chain([
            NO_HOOKS,
            ("diff.ignoreSubmodules", "dirty"),
            ("log.showSignature", "false"),
        ])
        .map(|(key, value)| (OsStr::new(key), OsStr::new(value)));
    let undo = undo
        .iter()
        .map(|(key, value)| (key.as_os_str(), value.as_os_str()));
    let mut variables = git_config_variables(fixed.chain(undo), inherited);
    variables.extend(NO_FETCH.map(|(key, value)| (key.to_owned(), value.into())));
    variables
}

/// Why a repository's config could not be read.
#[derive(Debug, thiserror::Error)]
pub enum GitConfigListingError {
    #[error("cannot resolve git")]
    Unresolvable(#[source] ResolveError),
    #[error("cannot run git")]
    Run(#[source] BoundedCommandError),
    #[error("git failed: {0}")]
    Failed(String),
    /// What its `.gitmodules` names is not known, and why.
    #[error("`.gitmodules` {0}")]
    Gitmodules(&'static str),
}

/// [`undoing_repository_commands`] for the repository `directory` is in, as a process with
/// `environment` sees it (the app's own when it has no variables), with the submodules its
/// `.gitmodules` never ignores. Nothing to undo when there is no git on its `PATH`. Blocking, at
/// most `timeout` for each call of git (two, and up to two more with a `.gitmodules`).
///
/// # Errors
///
/// When git cannot run, does not answer in time or fails, or `.gitmodules` cannot be read within
/// bounds: what the repository names is unknown.
pub fn repository_commands_undone(
    directory: &Path,
    environment: &dyn ProcessEnvironment,
    timeout: Duration,
) -> Result<Vec<(OsString, OsString)>, GitConfigListingError> {
    let program = match resolve_on_path(Path::new("git"), environment) {
        Ok(program) => program,
        Err(ResolveError::NotFound(_)) => return Ok(Vec::new()),
        Err(error @ ResolveError::NotUtf8(_)) => {
            return Err(GitConfigListingError::Unresolvable(error));
        }
    };
    let git = GitIn {
        program: Path::new(&program),
        variables: &environment.variables(),
        directory,
        timeout,
    };
    let mut listing = git.run_ok(&GIT_CONFIG_LISTING)?;
    listing.extend(gitmodules_ignores(&git)?);
    Ok(undoing_repository_commands(&listing))
}

/// A restricted git in `directory`, with `variables` as its environment.
pub(crate) struct GitIn<'a> {
    program: &'a Path,
    variables: &'a [(String, String)],
    pub(crate) directory: &'a Path,
    timeout: Duration,
}

impl GitIn<'_> {
    /// Its output, whatever its exit code.
    pub(crate) fn run<S: AsRef<OsStr>>(
        &self,
        args: &[S],
    ) -> Result<BoundedOutput, GitConfigListingError> {
        let mut git = BoundedCommand::new(self.program, self.timeout);
        git.environment(self.variables)
            .args(args)
            .current_dir(self.directory)
            .env("LC_ALL", "C")
            .with_restricted_git(&[]);
        git.run().map_err(GitConfigListingError::Run)
    }

    /// Its stdout; any exit code but 0 is an error.
    pub(crate) fn run_ok<S: AsRef<OsStr>>(
        &self,
        args: &[S],
    ) -> Result<Vec<u8>, GitConfigListingError> {
        let output = self.run(args)?;
        if !output.status.success() {
            return Err(GitConfigListingError::Failed(output.stderr_text()));
        }
        Ok(output.stdout)
    }
}

/// What `git config --show-scope --null --list` says about one key.
#[derive(Default)]
struct Setting<'a> {
    /// The last value of the user's own config (system, global, the environment).
    users: Option<&'a [u8]>,
    /// Whether the repository's config (or a file it includes) sets it.
    by_repository: bool,
}

/// The config that undoes the commands a repository's own config names, from what git prints for
/// [`GIT_CONFIG_LISTING`] in it: each gets back the value the user's own config
/// gives it, or none.
///
/// - `filter.<driver>`: `clean`, `smudge` and `process` are commands; `required` would make git
///   fail without them. Drivers of the user's config (Git LFS) are left alone.
/// - `lfs.extension.<name>`: commands Git LFS, a driver of the user's, runs on its own.
/// - `hook.<name>`: the hooks newer versions of git read from the config, which `core.hooksPath`
///   does not cover.
/// - `gpg.program` and `gpg.<format>.program`: what checks a signature, also when the format of a
///   `log` asks for it (`format.pretty`). Without a value of the user's, the program git uses by
///   itself.
/// - `diff.<driver>.textconv`: an empty one makes a `diff` fail, so `cat`, which shows the file as
///   it is (a binary one too).
/// - `diff.external` and `diff.<driver>.command`: git has no value for "none", so an empty one,
///   with which a `git diff` that would run it fails (nothing else does). `--no-ext-diff` turns
///   them off for a caller that writes the command.
/// - `submodule.<name>.ignore`: not a command, but with `none` git runs in the submodule, on the
///   commands of its config.
pub fn undoing_repository_commands(listing: &[u8]) -> Vec<(OsString, OsString)> {
    let mut settings: BTreeMap<&[u8], Setting<'_>> = BTreeMap::new();
    let mut fields = listing.split(|byte| *byte == 0);
    while let (Some(scope), Some(entry)) = (fields.next(), fields.next()) {
        // `<key>\n<value>`, or `<key>` alone (true). A key holds no newline.
        let mut parts = entry.splitn(2, |byte| *byte == b'\n');
        let key = match parts.next().unwrap_or_default() {
            // Two names of one setting: the last one set counts, whichever it is.
            b"gpg.program" => b"gpg.openpgp.program",
            key => key,
        };
        let value = parts.next().unwrap_or(b"true");
        let setting = settings.entry(key).or_default();
        if matches!(scope, b"system" | b"global" | b"command") {
            setting.users = Some(value);
        } else {
            setting.by_repository = true;
        }
    }
    settings
        .into_iter()
        .filter(|(_, setting)| setting.by_repository)
        .filter_map(|(key, setting)| undone(key, setting.users))
        .collect()
}

/// What undoes the repository's value of `key` when it names a command; `None` for other keys.
fn undone(key: &[u8], users: Option<&[u8]>) -> Option<(OsString, OsString)> {
    let variable_at = key.iter().rposition(|byte| *byte == b'.')?;
    let (section, variable) = (&key[..variable_at], &key[variable_at + 1..]);
    let without: &[u8] = if section.starts_with(b"hook.") {
        let enabled = [section, b".enabled"].concat();
        return Some((OsString::from_vec(enabled), "false".into()));
    } else if section.starts_with(b"filter.") {
        match variable {
            b"clean" | b"smudge" | b"process" => b"",
            b"required" => b"false",
            _ => return None,
        }
    } else if section.starts_with(b"lfs.extension.") && matches!(variable, b"clean" | b"smudge") {
        b""
    } else if section.starts_with(b"diff.") && variable == b"textconv" {
        b"cat"
    } else if key == b"diff.external" || (section.starts_with(b"diff.") && variable == b"command") {
        b""
    } else if section.starts_with(b"submodule.") && variable == b"ignore" {
        b"dirty"
    } else {
        match key {
            b"gpg.openpgp.program" => b"gpg",
            b"gpg.x509.program" => b"gpgsm",
            b"gpg.ssh.program" => b"ssh-keygen",
            _ => return None,
        }
    };
    Some((
        OsStr::from_bytes(key).to_owned(),
        OsStr::from_bytes(users.unwrap_or(without)).to_owned(),
    ))
}
