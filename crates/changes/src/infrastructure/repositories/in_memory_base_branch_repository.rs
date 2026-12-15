use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use shared::MutexExt;

use crate::domain::model::base_branch::BaseBranch;
use crate::domain::repositories::base_branch_repository::BaseBranchRepository;

/// Base branches in memory: they live as long as the app (the Settings module persists them
/// later).
#[derive(Default)]
pub(crate) struct InMemoryBaseBranchRepository {
    bases: Mutex<HashMap<PathBuf, BaseBranch>>,
}

impl BaseBranchRepository for InMemoryBaseBranchRepository {
    fn get(&self, repository: &Path) -> Option<BaseBranch> {
        self.bases.lock_unpoisoned().get(repository).cloned()
    }

    fn save(&self, repository: PathBuf, base: BaseBranch) {
        self.bases.lock_unpoisoned().insert(repository, base);
    }
}
