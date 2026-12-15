use std::collections::HashMap;

use crate::domain::model::file_change::FileChange;
use crate::domain::model::repo_path::RepoPath;
use crate::domain::types::change_status::ChangeStatus;
use crate::domain::types::changes_error::ChangesError;
use crate::domain::types::line_counts::LineCounts;

/// `git diff --name-status -z` and `git diff --numstat -z` of the same diff, joined into file
/// changes sorted by path.
///
/// - name-status: `M\0path\0`, and `R100\0old\0new\0` for renames and copies.
/// - numstat: `added\tremoved\tpath\0`, and `added\tremoved\t\0old\0new\0` for renames;
///   `-\t-\t` for binary files.
pub(crate) fn file_changes(
    name_status: &[u8],
    numstat: &[u8],
) -> Result<Vec<FileChange>, ChangesError> {
    let lines = line_counts(numstat)?;
    let mut tokens = fields(name_status);
    let mut changes = Vec::new();
    while let Some(code) = tokens.next() {
        let letter = code.chars().next().unwrap_or(' ');
        let status = ChangeStatus::from_git_letter(letter)
            .ok_or_else(|| malformed(&format!("unknown status `{code}`")))?;
        let first = tokens.next().ok_or_else(|| malformed("missing path"))?;
        let (path, previous_path) = if letter == 'R' || letter == 'C' {
            let second = tokens.next().ok_or_else(|| malformed("missing new path"))?;
            let previous = (letter == 'R').then(|| repo_path(&first)).transpose()?;
            (repo_path(&second)?, previous)
        } else {
            (repo_path(&first)?, None)
        };
        let counts = lines.get(path.as_str()).copied().flatten();
        changes.push(FileChange::new(status, path, previous_path, counts));
    }
    changes.sort_by(|a, b| a.path().cmp(b.path()));
    Ok(changes)
}

/// `+n −m` by (new) path; `None` for binary files.
fn line_counts(numstat: &[u8]) -> Result<HashMap<String, Option<LineCounts>>, ChangesError> {
    let mut tokens = fields(numstat);
    let mut counts = HashMap::new();
    while let Some(record) = tokens.next() {
        let mut parts = record.splitn(3, '\t');
        let added = parts.next().unwrap_or_default();
        let removed = parts
            .next()
            .ok_or_else(|| malformed("numstat without counts"))?;
        let mut path = parts.next().unwrap_or_default().to_owned();
        if path.is_empty() {
            // A rename: the old and the new path follow.
            let _old = tokens.next();
            path = tokens
                .next()
                .ok_or_else(|| malformed("numstat rename without paths"))?;
        }
        let lines = match (added.parse::<u32>(), removed.parse::<u32>()) {
            (Ok(added), Ok(removed)) => Some(LineCounts::new(added, removed)),
            _ => None,
        };
        counts.insert(path, lines);
    }
    Ok(counts)
}

/// The NUL-separated fields of a `-z` output (lossy UTF-8; the empty tail dropped).
pub(crate) fn fields(output: &[u8]) -> impl Iterator<Item = String> + '_ {
    output
        .split(|byte| *byte == 0)
        .filter(|field| !field.is_empty())
        .map(|field| String::from_utf8_lossy(field).into_owned())
}

pub(crate) fn repo_path(path: &str) -> Result<RepoPath, ChangesError> {
    RepoPath::new(path).map_err(|error| malformed(&error.to_string()))
}

pub(crate) fn malformed(detail: &str) -> ChangesError {
    ChangesError::GitFailed {
        command: "diff".to_owned(),
        message: format!("unexpected output: {detail}"),
    }
}
