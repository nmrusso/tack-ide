use std::sync::Arc;

use shared::RootAllowList;

use crate::application::mappers::pushed_changes_view::PushedChangesView;
use crate::application::ports::git::Git;
use crate::application::queries::list_pushed_changes_query::ListPushedChangesQuery;
use crate::application::validations::known_directory::known_directory;
use crate::domain::model::commits_apart::CommitsApart;
use crate::domain::model::file_change::FileChange;
use crate::domain::model::opened_worktree::OpenedWorktree;
use crate::domain::model::pushed_changes::PushedChanges;
use crate::domain::model::remote_branch::RemoteBranch;
use crate::domain::model::revision::Revision;
use crate::domain::types::changes_error::ChangesError;

/// What a pushed branch changes against its base, from what this repository last pushed or fetched
/// (the remote-tracking refs of `origin`): the files of a pull request, whatever the worktree has
/// now. It fetches nothing, whatever the user trusts; it says when the host is ahead of what is here.
///
/// Blocking (runs git): `Clone` for async entry points.
#[derive(Clone)]
pub struct ListPushedChangesHandler {
    git: Arc<dyn Git>,
    roots: RootAllowList,
}

impl ListPushedChangesHandler {
    pub(crate) fn new(git: Arc<dyn Git>, roots: RootAllowList) -> Self {
        Self { git, roots }
    }

    pub fn handle(&self, query: ListPushedChangesQuery) -> Result<PushedChangesView, ChangesError> {
        let directory = known_directory(&query.directory, &self.roots)?;
        let branch = RemoteBranch::new(query.branch)?;
        let base = RemoteBranch::new(query.base)?;
        let on_host = query.head_commit.map(Revision::new).transpose()?;
        let location = self.git.locate(&directory)?;
        let worktree = OpenedWorktree::of(directory, &location);

        let head = self.git.resolve_commit(&worktree, branch.pushed())?;
        let (merge_base, files) = match &head {
            Some(head) if query.with_files => self.files(&worktree, &base, head)?,
            _ => (None, Vec::new()),
        };
        let apart = match (self.git.resolve_commit(&worktree, branch.local())?, &head) {
            (Some(local), Some(pushed)) => self.git.commits_apart(&worktree, &local, pushed)?,
            _ => CommitsApart::default(),
        };
        let is_outdated = match &on_host {
            Some(on_host) => !self.has_commit(&worktree, head.as_deref(), on_host)?,
            None => false,
        };
        Ok(PushedChangesView::from(&PushedChanges {
            root: worktree.root().to_path_buf(),
            head,
            merge_base,
            files,
            is_outdated,
            apart,
        }))
    }

    /// Where the pushed branch, at `head`, left `base`, and what it changes since; nothing when
    /// `base` is not here.
    fn files(
        &self,
        worktree: &OpenedWorktree,
        base: &RemoteBranch,
        head: &str,
    ) -> Result<(Option<String>, Vec<FileChange>), ChangesError> {
        let Some(base) = self.git.resolve_commit(worktree, base.pushed())? else {
            return Ok((None, Vec::new()));
        };
        let Some(from) = self.git.merge_base(worktree, head, &base)? else {
            return Ok((None, Vec::new()));
        };
        let files = self.git.committed_changes_here(worktree, &from, head)?;
        Ok((Some(from), files))
    }

    /// Whether the pushed branch, at `head` here, has the host's last commit. It may be past it:
    /// the host was asked before the last push.
    fn has_commit(
        &self,
        worktree: &OpenedWorktree,
        head: Option<&str>,
        on_host: &Revision,
    ) -> Result<bool, ChangesError> {
        let Some(head) = head else {
            return Ok(false);
        };
        if head == on_host.as_str() {
            return Ok(true);
        }
        let Some(commit) = self.git.resolve_commit(worktree, on_host)? else {
            return Ok(false);
        };
        let common = self.git.merge_base(worktree, head, &commit)?;
        Ok(common.as_deref() == Some(commit.as_str()))
    }
}
