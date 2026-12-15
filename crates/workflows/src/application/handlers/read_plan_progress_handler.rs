use std::sync::Arc;

use crate::application::mappers::task_progress_view::TaskProgressView;
use crate::application::queries::read_plan_progress_query::ReadPlanProgressQuery;
use crate::application::services::artifact_lister::ArtifactLister;
use crate::application::services::workflow_resolver::{ResolveRequest, WorkflowResolver};
use crate::domain::types::workflow_error::WorkflowError;

/// The progress of the first task list of a session's location (the first with a progress that
/// `ListArtifacts` would give); `None` when there is none. It stops there, so a badge per session
/// does not list every artifact.
///
/// Blocking (filesystem, git): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct ReadPlanProgressHandler {
    resolver: Arc<WorkflowResolver>,
    lister: Arc<ArtifactLister>,
}

impl ReadPlanProgressHandler {
    pub(crate) fn new(resolver: Arc<WorkflowResolver>, lister: Arc<ArtifactLister>) -> Self {
        Self { resolver, lister }
    }

    pub fn handle(
        &self,
        query: ReadPlanProgressQuery,
    ) -> Result<Option<TaskProgressView>, WorkflowError> {
        let resolved = self.resolver.resolve(
            &query.root,
            ResolveRequest {
                branch: query.branch,
                session_name: query.session_name,
                ..ResolveRequest::default()
            },
        )?;
        let profile = resolved.profile()?;
        Ok(self
            .lister
            .first_progress(&resolved.root, profile, &resolved.variables))
    }
}
