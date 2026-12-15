use std::sync::Arc;

use crate::application::commands::export_workflow_to_repo_command::ExportWorkflowToRepoCommand;
use crate::application::mappers::workflow_setup_view::WorkflowSetupView;
use crate::application::services::artifact_change_publisher::ArtifactChangePublisher;
use crate::application::services::effective_profile::EffectiveProfile;
use crate::application::services::workflow_setup_reader::WorkflowSetupReader;
use crate::application::services::working_trees::WorkingTrees;
use crate::domain::model::workflow_profile::WorkflowProfile;
use crate::domain::types::workflow_error::WorkflowError;
use crate::domain::types::workflow_source::WorkflowSource;

/// Writes the project's profile in effect (set in the app or detected) to the repository as
/// `.tack/workflow.toml`, only when asked. Never overwrites a repository profile; nothing to
/// export (off, none) is `NoProfile`.
///
/// Blocking (filesystem, database, git): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct ExportWorkflowToRepoHandler {
    effective: Arc<EffectiveProfile>,
    trees: Arc<WorkingTrees>,
    publisher: Arc<ArtifactChangePublisher>,
    setup: Arc<WorkflowSetupReader>,
}

impl ExportWorkflowToRepoHandler {
    pub(crate) fn new(
        effective: Arc<EffectiveProfile>,
        trees: Arc<WorkingTrees>,
        publisher: Arc<ArtifactChangePublisher>,
        setup: Arc<WorkflowSetupReader>,
    ) -> Self {
        Self {
            effective,
            trees,
            publisher,
            setup,
        }
    }

    pub fn handle(
        &self,
        command: ExportWorkflowToRepoCommand,
    ) -> Result<WorkflowSetupView, WorkflowError> {
        let project_id = command.project_id;
        let root = self.effective.project_root(&project_id)?;
        let effective = self.effective.text_of_project(&root, &project_id)?;
        if effective.source == WorkflowSource::Repo {
            return Err(WorkflowError::ProfileAlreadyExists(
                self.effective.repo_file(&root)?.display().to_string(),
            ));
        }
        let text = effective.profile.ok_or(WorkflowError::NoProfile)?;
        WorkflowProfile::parse(&text)?;
        self.effective.create_repo_profile(&root, &text)?;
        tracing::info!(project_id, root = %root.display(), "workflow profile exported to the repository");
        self.publisher.setting_changed(&self.trees.roots(&root));
        self.setup.read(&project_id)
    }
}
