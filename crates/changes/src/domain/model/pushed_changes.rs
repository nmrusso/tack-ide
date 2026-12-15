use std::path::PathBuf;

use crate::domain::model::commits_apart::CommitsApart;
use crate::domain::model::file_change::FileChange;

/// What a pushed branch changes against its base, as this repository knows both from `origin`: no
/// local commit nor file of the working tree counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PushedChanges {
    /// The root of the worktree they were read from.
    pub(crate) root: PathBuf,
    /// The last pushed commit this repository knows; `None` when it has no remote-tracking ref.
    pub(crate) head: Option<String>,
    /// Where the pushed branch left its base; `None` when either is not here.
    pub(crate) merge_base: Option<String>,
    /// `merge_base` vs `head`.
    pub(crate) files: Vec<FileChange>,
    /// The host has commits this repository did not fetch.
    pub(crate) is_outdated: bool,
    /// The local branch (left) against the pushed one (right).
    pub(crate) apart: CommitsApart,
}
