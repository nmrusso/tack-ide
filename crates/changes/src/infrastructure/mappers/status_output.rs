use crate::domain::model::repo_path::RepoPath;
use crate::domain::types::changes_error::ChangesError;
use crate::infrastructure::mappers::diff_output::repo_path;

/// What `git status --porcelain=v2 -z --branch --untracked-files=all` says that a diff does not:
/// whether `HEAD` has a commit yet, and the untracked files.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct StatusOutput {
    /// `# branch.oid (initial)`: no commit yet.
    pub(crate) unborn: bool,
    pub(crate) untracked: Vec<RepoPath>,
}

impl StatusOutput {
    pub(crate) fn parse(output: &[u8]) -> Result<Self, ChangesError> {
        let mut status = Self::default();
        let mut records = output.split(|byte| *byte == 0).filter(|r| !r.is_empty());
        while let Some(record) = records.next() {
            let record = String::from_utf8_lossy(record);
            if let Some(oid) = record.strip_prefix("# branch.oid ") {
                status.unborn = oid == "(initial)";
            } else if let Some(path) = record.strip_prefix("? ") {
                // An untracked nested repository is listed as its folder (`sub/`).
                status
                    .untracked
                    .push(repo_path(path.trim_end_matches('/'))?);
            } else if record.starts_with("2 ") {
                // A rename entry carries its original path as the next field.
                records.next();
            }
        }
        Ok(status)
    }
}
