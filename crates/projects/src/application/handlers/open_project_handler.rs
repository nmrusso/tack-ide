use std::sync::{Arc, Mutex};

use shared::{Clock, EventBus, MutexExt};

use crate::application::commands::open_project_command::OpenProjectCommand;
use crate::application::mappers::project_view::ProjectView;
use crate::application::ports::directory_inspector::DirectoryInspector;
use crate::application::ports::new_project_defaults::NewProjectDefaults;
use crate::application::validations::absolute_project_path::absolute_project_path;
use crate::domain::events::project_opened::ProjectOpened;
use crate::domain::model::project::Project;
use crate::domain::model::project_root::ProjectRoot;
use crate::domain::repositories::project_repository::ProjectRepository;
use crate::domain::types::project_error::ProjectError;
use crate::domain::types::worktree_settings::WorktreeSettings;

/// Opens a folder as a project. The root is canonicalized, so the same folder reached through a
/// symlink or `..` is the same project: an open one is returned as is, a closed one is reopened
/// with its id. A new project gets the default worktree mode of Settings (`off` without them).
///
/// Blocking (asks the filesystem): async entry points run it on a blocking thread, which is why
/// it is `Clone`.
#[derive(Clone)]
pub struct OpenProjectHandler {
    repository: Arc<dyn ProjectRepository>,
    inspector: Arc<dyn DirectoryInspector>,
    clock: Arc<dyn Clock>,
    opened: Arc<dyn EventBus<ProjectOpened>>,
    defaults: Option<Arc<dyn NewProjectDefaults>>,
    /// Held while a project is looked up and saved, so two opens of one root make one project.
    changes: Arc<Mutex<()>>,
}

impl OpenProjectHandler {
    pub(crate) fn new(
        repository: Arc<dyn ProjectRepository>,
        inspector: Arc<dyn DirectoryInspector>,
        clock: Arc<dyn Clock>,
        opened: Arc<dyn EventBus<ProjectOpened>>,
        changes: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            repository,
            inspector,
            clock,
            opened,
            defaults: None,
            changes,
        }
    }

    /// New projects get what `defaults` says.
    pub(crate) fn with_defaults(mut self, defaults: Arc<dyn NewProjectDefaults>) -> Self {
        self.defaults = Some(defaults);
        self
    }

    pub fn handle(&self, command: OpenProjectCommand) -> Result<ProjectView, ProjectError> {
        let requested = absolute_project_path(&command.path)?;
        let root = ProjectRoot::new(self.inspector.canonical_directory(&requested)?)?;

        let _changing = self.changes.lock_unpoisoned();
        let now = self.clock.now();
        let project = match self.repository.find_by_root(&root) {
            Some(mut existing) => {
                if !existing.reopen(now) {
                    return Ok(ProjectView::from(&existing));
                }
                existing
            }
            None => {
                let mut project = Project::opened(root, now);
                if let Some(defaults) = &self.defaults {
                    project.change_worktree_settings(WorktreeSettings {
                        mode: defaults.worktree_mode(),
                        ..project.worktree_settings().clone()
                    });
                }
                project
            }
        };
        self.repository.save(project.clone())?;
        self.opened.publish(ProjectOpened {
            project_id: project.id(),
            root: project.root().clone(),
            name: project.name().to_owned(),
        });
        tracing::info!(project_id = %project.id(), root = %project.root().as_path().display(), "project opened");
        Ok(ProjectView::from(&project))
    }
}
