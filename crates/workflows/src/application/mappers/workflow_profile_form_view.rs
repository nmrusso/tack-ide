use serde::Serialize;

use crate::application::mappers::artifact_form_view::ArtifactFormView;
use crate::application::mappers::feature_form_view::FeatureFormView;
use crate::application::mappers::ticket_form_view::TicketFormView;
use crate::domain::types::profile_document::ProfileDocument;

/// A workflow profile as the settings form shows it (the one in effect, or a preset's): the same
/// content as `.tack/workflow.toml`. The form sends it back as a `WorkflowProfileDraft`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowProfileFormView {
    pub name: String,
    /// `None`: no ticket.
    pub ticket: Option<TicketFormView>,
    /// `None`: no `{feature}`.
    pub feature: Option<FeatureFormView>,
    pub artifacts: Vec<ArtifactFormView>,
}

impl From<&ProfileDocument> for WorkflowProfileFormView {
    /// The form of a profile document that passed `WorkflowProfile`'s checks.
    fn from(document: &ProfileDocument) -> Self {
        Self {
            name: document.workflow.name.clone(),
            ticket: document.ticket.as_ref().map(TicketFormView::from),
            feature: document.feature.as_ref().map(FeatureFormView::from),
            artifacts: document
                .artifacts
                .iter()
                .map(ArtifactFormView::from)
                .collect(),
        }
    }
}
