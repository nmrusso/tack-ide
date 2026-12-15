use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use shared::{Clock, EventBus, MutexExt, Timestamp};

use crate::application::ports::project_git::ProjectGit;
use crate::application::ports::worktree_change_listener::WorktreeChangeListener;
use crate::domain::events::project_worktrees_changed::ProjectWorktreesChanged;
use crate::domain::model::project::{Project, ProjectId};
use crate::domain::repositories::project_repository::ProjectRepository;
use crate::domain::repositories::project_worktrees_repository::ProjectWorktreesRepository;
use crate::domain::types::project_error::ProjectError;
use crate::domain::types::project_worktree::ProjectWorktree;
use crate::domain::types::unlisted_worktree_hint::UnlistedWorktreeHint;
use crate::domain::types::worktree_listing_failure::WorktreeListingFailure;

/// The worktrees of each project, as git lists them, shared by the handlers that list, create
/// and watch them: a listing is remembered, and `ProjectWorktreesChanged` is published when it
/// differs from the one before. A project outside git has none. One listing at a time, so
/// events leave in order. A listing that failed (git broken or hung) is the answer for a few
/// seconds (`WorktreeListingFailure`): lookups do not ask git again meanwhile. A lookup that
/// hints the listing is behind (`UnlistedWorktreeHint`) lists again, at most once a second per
/// hint.
#[derive(Clone)]
pub(crate) struct WorktreeCatalog {
    projects: Arc<dyn ProjectRepository>,
    git: Arc<dyn ProjectGit>,
    known: Arc<dyn ProjectWorktreesRepository>,
    changed: Arc<dyn EventBus<ProjectWorktreesChanged>>,
    clock: Arc<dyn Clock>,
    listing: Arc<Mutex<()>>,
    failures: Arc<Mutex<HashMap<ProjectId, WorktreeListingFailure>>>,
    relisted: Arc<Mutex<HashMap<(ProjectId, UnlistedWorktreeHint), Timestamp>>>,
}

impl WorktreeCatalog {
    pub(crate) fn new(
        projects: Arc<dyn ProjectRepository>,
        git: Arc<dyn ProjectGit>,
        known: Arc<dyn ProjectWorktreesRepository>,
        changed: Arc<dyn EventBus<ProjectWorktreesChanged>>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            projects,
            git,
            known,
            changed,
            clock,
            listing: Arc::new(Mutex::new(())),
            failures: Arc::new(Mutex::new(HashMap::new())),
            relisted: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub(crate) fn project(&self, id: ProjectId) -> Result<Project, ProjectError> {
        self.projects
            .get(id)
            .ok_or_else(|| ProjectError::ProjectNotFound(id.to_string()))
    }

    /// Lists `project`'s worktrees now (blocking: asks git), remembers them and publishes the
    /// change when they differ from the last listing. Right after a failed listing it fails the
    /// same way without asking git.
    pub(crate) fn refresh(&self, project: &Project) -> Result<Vec<ProjectWorktree>, ProjectError> {
        let _listing = self.listing.lock_unpoisoned();
        if let Some(error) = self.recent_failure(project.id()) {
            return Err(error);
        }
        let worktrees = match self.list(project) {
            Ok(worktrees) => worktrees,
            Err(error) => {
                self.failures.lock_unpoisoned().insert(
                    project.id(),
                    WorktreeListingFailure {
                        at: self.clock.now(),
                        error: error.clone(),
                    },
                );
                return Err(error);
            }
        };
        self.forget_failure(project.id());
        let previous = self.known.get(project.id());
        self.known.save(project.id(), worktrees.clone());
        if previous.as_ref() != Some(&worktrees) {
            tracing::info!(
                project_id = %project.id(),
                before = previous.as_ref().map(Vec::len),
                count = worktrees.len(),
                "project worktrees changed"
            );
            self.changed.publish(ProjectWorktreesChanged {
                project_id: project.id(),
                worktrees: worktrees.clone(),
            });
        }
        Ok(worktrees)
    }

    /// Lists `project`'s worktrees after the app changed them (a worktree was added), even
    /// right after a failed listing.
    pub(crate) fn refresh_after_change(
        &self,
        project: &Project,
    ) -> Result<Vec<ProjectWorktree>, ProjectError> {
        self.forget_failure(project.id());
        self.refresh(project)
    }

    /// Lists `project`'s worktrees again because a lookup hints the listing is behind, unless
    /// it already did for the same hint less than a second ago; `None` when it did not list.
    pub(crate) fn relist_for(
        &self,
        project: &Project,
        hint: UnlistedWorktreeHint,
    ) -> Option<Result<Vec<ProjectWorktree>, ProjectError>> {
        let now = self.clock.now();
        {
            let mut relisted = self.relisted.lock_unpoisoned();
            let key = (project.id(), hint);
            if !UnlistedWorktreeHint::may_relist(relisted.get(&key).copied(), now) {
                return None;
            }
            match &key.1 {
                UnlistedWorktreeHint::ClaudeWorktree(folder) => tracing::info!(
                    project_id = %project.id(),
                    folder = %folder.display(),
                    "work under .claude/worktrees in no listed worktree: listing the worktrees again"
                ),
                UnlistedWorktreeHint::OutsideEveryWorktree => tracing::debug!(
                    project_id = %project.id(),
                    "work outside every listed worktree: listing the worktrees again"
                ),
            }
            relisted.insert(key, now);
        }
        Some(self.refresh(project))
    }

    /// The last listing of `project`'s worktrees; listed now when there is none yet.
    pub(crate) fn known(&self, project: &Project) -> Result<Vec<ProjectWorktree>, ProjectError> {
        match self.known.get(project.id()) {
            Some(worktrees) => Ok(worktrees),
            None => self.refresh(project),
        }
    }

    /// The common git dir of `project`'s repository; `None` outside git.
    pub(crate) fn repository_of(&self, project: &Project) -> Result<Option<PathBuf>, ProjectError> {
        self.git.repository_of(project.root().as_path())
    }

    /// Forgets the listing of `project_id` (it was closed).
    pub(crate) fn forget(&self, project_id: ProjectId) {
        self.known.remove(project_id);
        self.forget_failure(project_id);
        self.relisted
            .lock_unpoisoned()
            .retain(|(id, _), _| *id != project_id);
    }

    /// What git answers about `project`: its worktrees, none outside git.
    fn list(&self, project: &Project) -> Result<Vec<ProjectWorktree>, ProjectError> {
        let root = project.root().as_path();
        match self.git.repository_of(root)? {
            Some(_) => self.git.worktrees(root),
            None => Ok(Vec::new()),
        }
    }

    /// The error of the last listing of `project_id` when it failed only moments ago.
    fn recent_failure(&self, project_id: ProjectId) -> Option<ProjectError> {
        let now = self.clock.now();
        self.failures
            .lock_unpoisoned()
            .get(&project_id)
            .filter(|failure| failure.is_recent(now))
            .map(|failure| failure.error.clone())
    }

    fn forget_failure(&self, project_id: ProjectId) {
        self.failures.lock_unpoisoned().remove(&project_id);
    }
}

impl WorktreeChangeListener for WorktreeCatalog {
    fn worktrees_may_have_changed(&self, project_id: ProjectId) {
        let Some(project) = self.projects.get(project_id).filter(Project::is_open) else {
            return;
        };
        if let Err(error) = self.refresh(&project) {
            tracing::warn!(%error, %project_id, "cannot list the project's worktrees");
        }
    }
}
