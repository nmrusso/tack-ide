use std::ffi::{OsStr, OsString};

const COUNT: &str = "GIT_CONFIG_COUNT";

/// The git config the app fixes on the git it runs for itself, whatever the repository says.
///
/// - `core.fsmonitor`: a command git runs to learn which files changed.
/// - `safe.bareRepository`: git would take a folder laid out as a bare repository, committed
///   inside a project as ordinary files, for a repository, and obey the config in it. Worktrees,
///   submodules and separate git dirs are found through their `.git` and keep working.
///
/// Never on what runs for the user (terminals, agent sessions, runs): their git is theirs.
pub const GIT_CONFIG_PINS: [(&str, &str); 2] = [
    ("core.fsmonitor", "false"),
    ("safe.bareRepository", "explicit"),
];

/// [`GIT_CONFIG_PINS`] as the variables any git started under a process reads
/// ([`git_config_variables`]), for a process that may run git.
pub fn git_config_pin_variables(
    inherited: impl Fn(&str) -> Option<OsString>,
) -> Vec<(String, OsString)> {
    git_config_variables(GIT_CONFIG_PINS, inherited)
}

/// `entries` (key, value) as `GIT_CONFIG_COUNT`, `GIT_CONFIG_KEY_<n>` and `GIT_CONFIG_VALUE_<n>`:
/// they win over every config file, and a key may hold any character (`-c` splits at the first
/// `=`).
///
/// `inherited` looks a variable up in the environment the process otherwise gets: the entries go
/// after the config already there, which stays (a later value wins). A count git would refuse is
/// taken as none.
pub(crate) fn git_config_variables<K: AsRef<OsStr>, V: AsRef<OsStr>>(
    entries: impl IntoIterator<Item = (K, V)>,
    inherited: impl Fn(&str) -> Option<OsString>,
) -> Vec<(String, OsString)> {
    let mut total = inherited(COUNT)
        .and_then(|count| count.to_str()?.trim().parse::<u32>().ok())
        .map_or(0, u64::from);
    let mut variables = Vec::new();
    for (key, value) in entries {
        variables.push((
            format!("GIT_CONFIG_KEY_{total}"),
            key.as_ref().to_os_string(),
        ));
        variables.push((
            format!("GIT_CONFIG_VALUE_{total}"),
            value.as_ref().to_os_string(),
        ));
        total += 1;
    }
    variables.push((COUNT.to_owned(), total.to_string().into()));
    variables
}
