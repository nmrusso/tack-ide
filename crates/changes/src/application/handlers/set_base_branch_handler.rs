use std::sync::Arc;

use shared::RootAllowList;

use shared::EventBus;

use crate::application::commands::set_base_branch_command::SetBaseBranchCommand;
use crate::application::ports::git::Git;
use crate::application::services::change_set_reader::ChangeSetReader;
use crate::application::validations::known_directory::known_directory;
use crate::domain::events::changes_updated::ChangesUpdated;
use crate::domain::model::base_branch::BaseBranch;
use crate::domain::model::opened_worktree::OpenedWorktree;
use crate::domain::repositories::base_branch_repository::BaseBranchRepository;
use crate::domain::types::changes_error::ChangesError;
use crate::domain::types::refresh_reason::RefreshReason;

/// Chooses the base branch of a repository (every worktree of it). The branch must exist,
/// locally or on `origin`. Publishes `ChangesUpdated`: the "on the branch" group changed.
///
/// Blocking (runs git): `Clone` for async entry points.
#[derive(Clone)]
pub struct SetBaseBranchHandler {
    git: Arc<dyn Git>,
    change_sets: Arc<ChangeSetReader>,
    bases: Arc<dyn BaseBranchRepository>,
    updated: Arc<dyn EventBus<ChangesUpdated>>,
    roots: RootAllowList,
}

impl SetBaseBranchHandler {
    pub(crate) fn new(
        git: Arc<dyn Git>,
        change_sets: Arc<ChangeSetReader>,
        bases: Arc<dyn BaseBranchRepository>,
        updated: Arc<dyn EventBus<ChangesUpdated>>,
        roots: RootAllowList,
    ) -> Self {
        Self {
            git,
            change_sets,
            bases,
            updated,
            roots,
        }
    }

    pub fn handle(&self, command: SetBaseBranchCommand) -> Result<(), ChangesError> {
        let directory = known_directory(&command.directory, &self.roots)?;
        let base = BaseBranch::new(command.branch)?;
        let location = self.git.locate(&directory)?;
        if self
            .change_sets
            .resolve_base(&OpenedWorktree::of(directory, &location), &base)?
            .is_none()
        {
            return Err(ChangesError::BaseBranchNotFound(base.to_string()));
        }
        tracing::info!(repository = %location.repository.display(), base = %base, "base branch set");
        self.bases.save(location.repository.clone(), base);
        self.updated.publish(ChangesUpdated {
            root: location.root,
            repository: location.repository,
            reasons: vec![RefreshReason::OnDemand],
        });
        Ok(())
    }
}
