use std::sync::Arc;

use crate::application::mappers::session_workflow_view::SessionWorkflowView;
use crate::application::mappers::ticket_view::TicketView;
use crate::application::mappers::workflow_profile_view::WorkflowProfileView;
use crate::application::queries::resolve_session_workflow_query::ResolveSessionWorkflowQuery;
use crate::application::services::ticket_resolver::TicketResolver;
use crate::application::services::workflow_resolver::{ResolveRequest, WorkflowResolver};
use crate::application::validations::optional_text::optional_text;
use crate::domain::types::workflow_error::WorkflowError;

/// The workflow of a session's location: profile (and where it comes from), branch, ticket (with
/// the candidates to pick from when it came from the ticket folders the branch changed) and
/// feature.
///
/// Blocking (reads the profile, may ask git): async entry points run it on a blocking thread,
/// which is why it is `Clone`.
#[derive(Clone)]
pub struct ResolveSessionWorkflowHandler {
    resolver: Arc<WorkflowResolver>,
    tickets: Arc<TicketResolver>,
}

impl ResolveSessionWorkflowHandler {
    pub(crate) fn new(resolver: Arc<WorkflowResolver>, tickets: Arc<TicketResolver>) -> Self {
        Self { resolver, tickets }
    }

    pub fn handle(
        &self,
        query: ResolveSessionWorkflowQuery,
    ) -> Result<SessionWorkflowView, WorkflowError> {
        let picked = optional_text(query.ticket);
        let resolved = self.resolver.resolve(
            &query.root,
            ResolveRequest {
                branch: query.branch,
                session_name: query.session_name,
                feature: query.feature,
                ticket: picked.clone(),
            },
        )?;
        let mut candidates = resolved.ticket.candidates.clone();
        // A pick that was honored skipped detection: the picker still needs the candidates.
        if let (Some(_), Some(profile), true) = (&picked, &resolved.profile, candidates.is_empty())
        {
            candidates = self
                .tickets
                .detect(&resolved.root, profile, resolved.branch.as_deref())
                .candidates;
        }
        let ticket = resolved.ticket.ticket.clone().map(TicketView::from);
        Ok(SessionWorkflowView {
            root: resolved.root.display().to_string(),
            branch: resolved.branch.clone(),
            profile: resolved.profile.as_ref().map(WorkflowProfileView::from),
            ticket,
            source: Some(resolved.source.into()),
            preset: resolved.preset.map(Into::into),
            feature: resolved.feature.clone(),
            ticket_candidates: candidates,
        })
    }
}
