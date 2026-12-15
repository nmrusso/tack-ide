use crate::domain::model::file_status_entry::FileStatusEntry;
use crate::domain::types::changes_error::ChangesError;
use crate::domain::types::file_status::FileStatus;
use crate::infrastructure::mappers::diff_output::{malformed, repo_path};

/// The files `git status --porcelain=v2 -z --untracked-files=all` lists, with their status.
///
/// - `1 XY sub mH mI mW hH hI path`: a tracked file changed (X index, Y working tree).
/// - `2 XY sub mH mI mW hH hI Xscore path\0origPath`: renamed or copied in the index.
/// - `u XY sub m1 m2 m3 mW h1 h2 h3 path`: unmerged (a conflict).
/// - `? path`: untracked (a nested repository as its folder, `sub/`).
/// - Headers (`#`) and ignored files (`!`) are skipped.
pub(crate) fn file_status_entries(output: &[u8]) -> Result<Vec<FileStatusEntry>, ChangesError> {
    let mut records = output
        .split(|byte| *byte == 0)
        .filter(|record| !record.is_empty())
        .map(String::from_utf8_lossy);
    let mut entries = Vec::new();
    while let Some(record) = records.next() {
        let (kind, rest) = record.split_at(1);
        let entry = match kind {
            "1" => tracked(rest, 7)?,
            "2" => {
                // The original path follows as its own field.
                records.next();
                tracked(rest, 8)?
            }
            "u" => FileStatusEntry::new(
                repo_path(path_after(rest, 9)?)?,
                FileStatus::Conflicted,
                false,
            ),
            "?" => FileStatusEntry::new(
                repo_path(rest.trim_start().trim_end_matches('/'))?,
                FileStatus::Untracked,
                false,
            ),
            _ => continue,
        };
        entries.push(entry);
    }
    Ok(entries)
}

/// A `1`/`2` record: `XY` first, the path after `fields` space-separated fields.
fn tracked(rest: &str, fields: usize) -> Result<FileStatusEntry, ChangesError> {
    let mut letters = rest.trim_start().chars();
    let (Some(index), Some(worktree)) = (letters.next(), letters.next()) else {
        return Err(malformed("status without XY"));
    };
    Ok(FileStatusEntry::new(
        repo_path(path_after(rest, fields)?)?,
        FileStatus::of_tracked(index, worktree),
        index != '.',
    ))
}

/// The path of a record: what follows its first `fields` fields (it may contain spaces).
fn path_after(rest: &str, fields: usize) -> Result<&str, ChangesError> {
    rest.trim_start()
        .splitn(fields + 1, ' ')
        .nth(fields)
        .filter(|path| !path.is_empty())
        .ok_or_else(|| malformed("status record without a path"))
}
