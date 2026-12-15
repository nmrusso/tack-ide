use std::sync::Arc;

use crate::application::commands::sync_worktree_watches_command::SyncWorktreeWatchesCommand;
use crate::application::ports::worktree_watcher::WorktreeWatcher;
use crate::application::services::worktree_catalog::WorktreeCatalog;
use crate::application::services::worktree_watching::WorktreeWatching;
use crate::domain::repositories::project_repository::ProjectRepository;

/// Watches the worktree registry of every open project in git that is not watched yet (and
/// lists its worktrees), and stops watching the projects that were closed (forgetting their
/// worktrees). A project that cannot be watched is logged and left unwatched. Blocking (git).
/// One sync at a time (and never during `UnwatchAllWorktrees`): an open and a close racing
/// never leave a closed project watched. After `UnwatchAllWorktrees` (the app is exiting) it
/// does nothing.
#[derive(Clone)]
pub struct SyncWorktreeWatchesHandler {
    projects: Arc<dyn ProjectRepository>,
    catalog: WorktreeCatalog,
    watcher: Arc<dyn WorktreeWatcher>,
    watching: WorktreeWatching,
}

impl SyncWorktreeWatchesHandler {
    pub(crate) fn new(
        projects: Arc<dyn ProjectRepository>,
        catalog: WorktreeCatalog,
        watcher: Arc<dyn WorktreeWatcher>,
        watching: WorktreeWatching,
    ) -> Self {
        Self {
            projects,
            catalog,
            watcher,
            watching,
        }
    }

    pub fn handle(&self, _command: SyncWorktreeWatchesCommand) {
        if !self.watching.sync_unless_stopped(|| self.sync()) {
            tracing::info!("worktree watching was stopped (the app is exiting): sync skipped");
        }
    }

    fn sync(&self) {
        let watched = self.watcher.watched();
        for project in self.projects.all() {
            let is_watched = watched.contains(&project.id());
            if !project.is_open() {
                if is_watched {
                    self.watcher.unwatch(project.id());
                }
                self.catalog.forget(project.id());
                continue;
            }
            if is_watched {
                continue;
            }
            let repository = match self.catalog.repository_of(&project) {
                Ok(Some(repository)) => repository,
                Ok(None) => continue,
                Err(error) => {
                    tracing::warn!(%error, project_id = %project.id(), "cannot locate the project's repository");
                    continue;
                }
            };
            if let Err(error) =
                self.watcher
                    .watch(project.id(), &repository, Arc::new(self.catalog.clone()))
            {
                tracing::warn!(%error, project_id = %project.id(), "cannot watch the project's worktrees");
            }
            if let Err(error) = self.catalog.refresh(&project) {
                tracing::warn!(%error, project_id = %project.id(), "cannot list the project's worktrees");
            }
        }
    }
}
