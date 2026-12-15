use std::collections::HashMap;
use std::sync::Mutex;

use shared::MutexExt;

use crate::domain::model::project::ProjectId;
use crate::domain::repositories::project_worktrees_repository::ProjectWorktreesRepository;
use crate::domain::types::project_worktree::ProjectWorktree;

/// The last listing of each project's worktrees, in memory (git is the source of truth).
#[derive(Default)]
pub(crate) struct InMemoryProjectWorktreesRepository {
    listings: Mutex<HashMap<ProjectId, Vec<ProjectWorktree>>>,
}

impl ProjectWorktreesRepository for InMemoryProjectWorktreesRepository {
    fn get(&self, project_id: ProjectId) -> Option<Vec<ProjectWorktree>> {
        self.listings.lock_unpoisoned().get(&project_id).cloned()
    }

    fn save(&self, project_id: ProjectId, worktrees: Vec<ProjectWorktree>) {
        self.listings
            .lock_unpoisoned()
            .insert(project_id, worktrees);
    }

    fn remove(&self, project_id: ProjectId) {
        self.listings.lock_unpoisoned().remove(&project_id);
    }
}
