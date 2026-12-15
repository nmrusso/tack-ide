use std::sync::Arc;

use crate::application::mappers::workflow_setup_view::WorkflowSetupView;
use crate::application::services::artifact_change_publisher::ArtifactChangePublisher;
use crate::application::services::effective_profile::EffectiveProfile;
use crate::application::services::workflow_setup_reader::WorkflowSetupReader;
use crate::application::services::working_trees::WorkingTrees;
use crate::domain::model::project_workflow::ProjectWorkflow;
use crate::domain::repositories::project_workflow_repository::ProjectWorkflowRepository;
use crate::domain::types::workflow_error::WorkflowError;

/// Changes a project's workflow setting in the app (never in the repository): every working tree
/// of the project is told (`ArtifactsChanged`, no paths) and the new setup is answered. Shared by
/// the save and off use cases.
///
/// Blocking (filesystem, database, git).
pub(crate) struct WorkflowSetupWriter {
    effective: Arc<EffectiveProfile>,
    trees: Arc<WorkingTrees>,
    store: Arc<dyn ProjectWorkflowRepository>,
    publisher: Arc<ArtifactChangePublisher>,
    setup: Arc<WorkflowSetupReader>,
}

impl WorkflowSetupWriter {
    pub(crate) fn new(
        effective: Arc<EffectiveProfile>,
        trees: Arc<WorkingTrees>,
        store: Arc<dyn ProjectWorkflowRepository>,
        publisher: Arc<ArtifactChangePublisher>,
        setup: Arc<WorkflowSetupReader>,
    ) -> Self {
        Self {
            effective,
            trees,
            store,
            publisher,
            setup,
        }
    }

    /// Stores the workflow `workflow` builds as the project's setting. Refused with
    /// `RepoProfileWins` while the repository has its own profile, before `workflow` is asked.
    pub(crate) fn store(
        &self,
        project_id: &str,
        workflow: impl FnOnce() -> Result<ProjectWorkflow, WorkflowError>,
    ) -> Result<WorkflowSetupView, WorkflowError> {
        let root = self.effective.project_root(project_id)?;
        if self.effective.has_repo_profile(&root)? {
            return Err(WorkflowError::RepoProfileWins(
                self.effective.repo_file(&root)?.display().to_string(),
            ));
        }
        self.store.save(&workflow()?)?;
        tracing::info!(project_id, "workflow setting stored in the app");
        self.publisher.setting_changed(&self.trees.roots(&root));
        self.setup.read(project_id)
    }

    /// Forgets the project's setting: back to the detected convention.
    pub(crate) fn forget(&self, project_id: &str) -> Result<WorkflowSetupView, WorkflowError> {
        let root = self.effective.project_root(project_id)?;
        self.store.remove(project_id)?;
        tracing::info!(project_id, "workflow setting forgotten in the app");
        self.publisher.setting_changed(&self.trees.roots(&root));
        self.setup.read(project_id)
    }
}
