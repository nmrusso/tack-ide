use std::path::PathBuf;
use std::sync::Arc;

use crate::application::services::effective_profile::{EffectiveProfile, EffectiveWorkflow};
use crate::application::services::feature_resolver::FeatureResolver;
use crate::application::services::ticket_resolver::{TicketChoice, TicketResolver};
use crate::application::services::working_trees::WorkingTrees;
use crate::application::validations::optional_text::optional_text;
use crate::domain::model::path_variables::PathVariables;
use crate::domain::model::workflow_profile::WorkflowProfile;
use crate::domain::types::workflow_error::WorkflowError;
use crate::domain::types::workflow_preset::WorkflowPreset;
use crate::domain::types::workflow_source::WorkflowSource;

/// What a request says about a working tree beyond its root; blank values count as not given.
#[derive(Debug, Clone, Default)]
pub(crate) struct ResolveRequest {
    /// Not given: git is asked.
    pub(crate) branch: Option<String>,
    pub(crate) session_name: Option<String>,
    /// The feature folder the user picked.
    pub(crate) feature: Option<String>,
    /// The ticket picked or answered before (see `TicketResolver::choose`).
    pub(crate) ticket: Option<String>,
}

/// A working tree with its profile (if it has one), branch, ticket, feature and path variables.
pub(crate) struct ResolvedWorkflow {
    pub(crate) root: PathBuf,
    pub(crate) branch: Option<String>,
    pub(crate) source: WorkflowSource,
    pub(crate) preset: Option<WorkflowPreset>,
    pub(crate) profile: Option<WorkflowProfile>,
    pub(crate) feature: Option<String>,
    pub(crate) ticket: TicketChoice,
    pub(crate) variables: PathVariables,
}

impl ResolvedWorkflow {
    /// The profile, or `NoProfile`.
    pub(crate) fn profile(&self) -> Result<&WorkflowProfile, WorkflowError> {
        self.profile.as_ref().ok_or(WorkflowError::NoProfile)
    }
}

/// Puts a working tree's profile in effect, branch, ticket and feature together into its path
/// variables; shared by every use case that looks at a session's location.
pub(crate) struct WorkflowResolver {
    effective: Arc<EffectiveProfile>,
    tickets: Arc<TicketResolver>,
    features: Arc<FeatureResolver>,
    trees: Arc<WorkingTrees>,
}

impl WorkflowResolver {
    pub(crate) fn new(
        effective: Arc<EffectiveProfile>,
        tickets: Arc<TicketResolver>,
        features: Arc<FeatureResolver>,
        trees: Arc<WorkingTrees>,
    ) -> Self {
        Self {
            effective,
            tickets,
            features,
            trees,
        }
    }

    /// The working tree `root` (it must be known) with the profile in effect there. An
    /// unreadable or invalid profile fails.
    pub(crate) fn resolve(
        &self,
        root: &str,
        request: ResolveRequest,
    ) -> Result<ResolvedWorkflow, WorkflowError> {
        let root = self.effective.root(root)?;
        let effective = self.effective.at(&root)?;
        Ok(self.resolve_with(root, effective, request))
    }

    /// `resolve` with a given profile (a preview of a profile being edited).
    pub(crate) fn resolve_with(
        &self,
        root: PathBuf,
        effective: EffectiveWorkflow,
        request: ResolveRequest,
    ) -> ResolvedWorkflow {
        let branch = optional_text(request.branch).or_else(|| self.trees.branch(&root));
        let session_name = optional_text(request.session_name);
        let (feature, ticket, variables) = match &effective.profile {
            Some(profile) => {
                let feature = self
                    .features
                    .choose(
                        &root,
                        profile,
                        branch.as_deref(),
                        optional_text(request.feature).as_deref(),
                    )
                    .and_then(|choice| choice.current);
                let ticket = self.tickets.choose(
                    &root,
                    profile,
                    branch.as_deref(),
                    optional_text(request.ticket).as_deref(),
                );
                let mut variables = profile.variables(
                    branch.as_deref(),
                    session_name.as_deref(),
                    feature.as_deref(),
                );
                variables.ticket = ticket.ticket.as_ref().map(|ticket| ticket.id.clone());
                (feature, ticket, variables)
            }
            None => (
                None,
                TicketChoice::default(),
                PathVariables {
                    branch: branch.clone(),
                    session_name,
                    ..PathVariables::default()
                },
            ),
        };
        ResolvedWorkflow {
            root,
            branch,
            source: effective.source,
            preset: effective.preset,
            profile: effective.profile,
            feature,
            ticket,
            variables,
        }
    }
}
