use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::git_restrictions::{GitConfigListingError, GitIn};

/// The most of a `.gitmodules` that is read.
const MAX_GITMODULES_BYTES: u64 = 256 * 1024;
/// The most submodules it may set `ignore` for: each takes two variables of the environment.
const MAX_IGNORES: usize = 1000;
/// Where `.gitmodules` is when it is not on disk, in the order git looks.
const COMMITTED: [&str; 2] = [":.gitmodules", "HEAD:.gitmodules"];

/// The `submodule.<name>.ignore` that the repository's `.gitmodules` sets, each as `git config
/// --show-scope --null --list` would print it if the repository's own config did. Read from
/// where git reads it: the file on disk, else the index, else the last commit. One call of git
/// when there is none.
///
/// # Errors
///
/// When it cannot be read, is over a limit or is not a plain file (git follows a link).
pub(crate) fn gitmodules_ignores(git: &GitIn<'_>) -> Result<Vec<u8>, GitConfigListingError> {
    let Some(listed) = listed_gitmodules(git)? else {
        return Ok(Vec::new());
    };
    let listed = Path::new(std::ffi::OsStr::from_bytes(&listed));
    let file = git.directory.join(listed);
    let entries = match fs::symlink_metadata(&file) {
        Ok(found) if !found.is_file() => {
            return Err(GitConfigListingError::Gitmodules("is not a plain file"));
        }
        Ok(found) => {
            within_limit(found.len())?;
            let args = ["config", "--null", "--list", "--file"].map(AsRef::as_ref);
            git.run_ok(&[&args[..], &[listed.as_os_str()]].concat())?
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => committed_entries(git)?,
        Err(_) => return Err(GitConfigListingError::Gitmodules("cannot be read")),
    };
    ignores(&entries)
}

/// The path of the repository's `.gitmodules` from git's folder, if it is on disk, in the index or
/// in the last commit; `None` too where git finds no repository it would work in.
fn listed_gitmodules(git: &GitIn<'_>) -> Result<Option<Vec<u8>>, GitConfigListingError> {
    let list = |last_commit: &[&'static str]| {
        let args = [
            &["ls-files", "--cached", "--others", "-z"],
            last_commit,
            &["--", ":(top).gitmodules"],
        ];
        git.run(&args.concat())
    };
    let mut output = list(&["--with-tree=HEAD"])?;
    if !output.status.success() {
        let reason = output.stderr_text();
        if ["not a git repository", "dubious ownership"]
            .iter()
            .any(|refusal| reason.contains(refusal))
        {
            return Ok(None);
        }
        // No commit yet.
        output = list(&[])?;
    }
    if !output.status.success() {
        return Err(GitConfigListingError::Failed(output.stderr_text()));
    }
    let first = output.stdout.split(|byte| *byte == 0).next();
    Ok(first.filter(|path| !path.is_empty()).map(<[u8]>::to_vec))
}

/// What the `.gitmodules` of the index, else of the last commit, says.
fn committed_entries(git: &GitIn<'_>) -> Result<Vec<u8>, GitConfigListingError> {
    for blob in COMMITTED {
        let size = git.run(&["cat-file", "-s", blob])?;
        if !size.status.success() {
            continue;
        }
        let size = String::from_utf8_lossy(&size.stdout).trim().parse();
        within_limit(size.unwrap_or(u64::MAX))?;
        return git.run_ok(&["config", "--null", "--list", "--blob", blob]);
    }
    Err(GitConfigListingError::Gitmodules("cannot be read"))
}

fn within_limit(bytes: u64) -> Result<(), GitConfigListingError> {
    if bytes > MAX_GITMODULES_BYTES {
        return Err(GitConfigListingError::Gitmodules("is too long"));
    }
    Ok(())
}

/// The `submodule.<name>.ignore` of `entries` (`<key>\n<value>`, each ended by a NUL), with a scope.
fn ignores(entries: &[u8]) -> Result<Vec<u8>, GitConfigListingError> {
    let set: Vec<&[u8]> = entries
        .split(|byte| *byte == 0)
        .filter(|entry| {
            let key = entry.split(|byte| *byte == b'\n').next().unwrap_or(entry);
            key.starts_with(b"submodule.") && key.ends_with(b".ignore")
        })
        .collect();
    if set.len() > MAX_IGNORES {
        return Err(GitConfigListingError::Gitmodules(
            "names too many submodules",
        ));
    }
    Ok(set
        .into_iter()
        .flat_map(|entry| [b"local\0", entry, b"\0"].concat())
        .collect())
}
