use std::sync::Arc;

use crate::application::mappers::ticket_view::TicketView;
use crate::application::mappers::workflow_preview_view::WorkflowPreviewView;
use crate::application::queries::preview_workflow_query::PreviewWorkflowQuery;
use crate::application::services::artifact_lister::ArtifactLister;
use crate::application::services::effective_profile::{EffectiveProfile, EffectiveWorkflow};
use crate::application::services::workflow_resolver::{ResolveRequest, WorkflowResolver};
use crate::application::validations::optional_text::optional_text;
use crate::domain::types::workflow_error::WorkflowError;
use crate::domain::types::workflow_source::WorkflowSource;

/// What a profile being edited would show in a working tree, without saving it. An invalid
/// profile is `InvalidProfile` (the message says why, for the form).
///
/// Blocking (filesystem, git): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct PreviewWorkflowHandler {
    effective: Arc<EffectiveProfile>,
    resolver: Arc<WorkflowResolver>,
    lister: Arc<ArtifactLister>,
}

impl PreviewWorkflowHandler {
    pub(crate) fn new(
        effective: Arc<EffectiveProfile>,
        resolver: Arc<WorkflowResolver>,
        lister: Arc<ArtifactLister>,
    ) -> Self {
        Self {
            effective,
            resolver,
            lister,
        }
    }

    pub fn handle(
        &self,
        query: PreviewWorkflowQuery,
    ) -> Result<WorkflowPreviewView, WorkflowError> {
        let root = match optional_text(query.root) {
            Some(root) => self.effective.root(&root)?,
            None => self.effective.project_root(&query.project_id)?,
        };
        let profile = query.profile.to_profile()?;
        let resolved = self.resolver.resolve_with(
            root,
            EffectiveWorkflow {
                source: WorkflowSource::App,
                preset: None,
                profile: Some(profile),
            },
            ResolveRequest {
                branch: query.branch,
                feature: query.feature,
                ..ResolveRequest::default()
            },
        );
        let profile = resolved.profile()?;
        let listing = self
            .lister
            .list(&resolved.root, profile, &resolved.variables);
        Ok(WorkflowPreviewView {
            root: resolved.root.display().to_string(),
            ticket: resolved.ticket.ticket.clone().map(TicketView::from),
            artifacts: listing.artifacts,
            is_cut: listing.is_cut,
            branch: resolved.branch.clone(),
            feature: resolved.feature.clone(),
        })
    }
}
