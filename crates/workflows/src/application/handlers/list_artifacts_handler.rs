use std::sync::Arc;

use crate::application::mappers::artifact_listing_view::ArtifactListingView;
use crate::application::queries::list_artifacts_query::ListArtifactsQuery;
use crate::application::services::artifact_lister::ArtifactLister;
use crate::application::services::workflow_resolver::{ResolveRequest, WorkflowResolver};
use crate::domain::types::workflow_error::WorkflowError;

/// The profile's artifacts for a session's location: each one's files and, for task lists, their
/// progress. A file that cannot be read is listed without progress (and logged) rather than
/// failing the whole panel. All of them share one budget (`artifact_limits`).
///
/// Blocking (filesystem, git): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct ListArtifactsHandler {
    resolver: Arc<WorkflowResolver>,
    lister: Arc<ArtifactLister>,
}

impl ListArtifactsHandler {
    pub(crate) fn new(resolver: Arc<WorkflowResolver>, lister: Arc<ArtifactLister>) -> Self {
        Self { resolver, lister }
    }

    pub fn handle(&self, query: ListArtifactsQuery) -> Result<ArtifactListingView, WorkflowError> {
        let resolved = self.resolver.resolve(
            &query.root,
            ResolveRequest {
                branch: query.branch,
                session_name: query.session_name,
                feature: query.feature,
                ticket: query.ticket,
            },
        )?;
        let profile = resolved.profile()?;
        Ok(self
            .lister
            .list(&resolved.root, profile, &resolved.variables))
    }
}
