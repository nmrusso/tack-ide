use std::sync::Arc;

use shared::RootAllowList;

use crate::application::commands::create_workflow_profile_command::CreateWorkflowProfileCommand;
use crate::application::mappers::workflow_profile_view::WorkflowProfileView;
use crate::application::ports::workflow_profile_source::WorkflowProfileSource;
use crate::application::services::repo_profile::RepoProfile;
use crate::application::validations::known_root::known_root;
use crate::domain::model::workflow_profile::WorkflowProfile;
use crate::domain::types::sdd_template::SDD_PROFILE_TEMPLATE;
use crate::domain::types::workflow_error::WorkflowError;

/// Gives a project the bundled SDD profile. The app never rewrites a user's profile: any
/// existing one (even an invalid one) is left alone.
///
/// Blocking (filesystem): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct CreateWorkflowProfileHandler {
    source: Arc<dyn WorkflowProfileSource>,
    roots: RootAllowList,
}

impl CreateWorkflowProfileHandler {
    pub(crate) fn new(source: Arc<dyn WorkflowProfileSource>, roots: RootAllowList) -> Self {
        Self { source, roots }
    }

    pub fn handle(
        &self,
        command: CreateWorkflowProfileCommand,
    ) -> Result<WorkflowProfileView, WorkflowError> {
        let root = known_root(&command.root, &self.roots)?;
        if let Some(existing) = RepoProfile::read(self.source.as_ref(), &root)? {
            return Err(WorkflowError::ProfileAlreadyExists(
                RepoProfile::file_in(&root, existing.file)
                    .display()
                    .to_string(),
            ));
        }
        let profile = WorkflowProfile::parse(SDD_PROFILE_TEMPLATE)?;
        RepoProfile::create(self.source.as_ref(), &root, SDD_PROFILE_TEMPLATE)?;
        tracing::info!(root = %root.display(), "workflow profile created from the SDD template");
        Ok(WorkflowProfileView::from(&profile))
    }
}
