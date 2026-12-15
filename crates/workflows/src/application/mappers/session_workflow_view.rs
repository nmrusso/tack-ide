use serde::Serialize;

use crate::application::mappers::ticket_view::TicketView;
use crate::application::mappers::workflow_preset_view::WorkflowPresetView;
use crate::application::mappers::workflow_profile_view::WorkflowProfileView;
use crate::application::mappers::workflow_source_view::WorkflowSourceView;

/// The workflow of a session's location. Without a profile, `profile` is `null` (the UI offers
/// to set one up); `source` says where the one in effect comes from (`detected`: show the small
/// "Detected: <preset> · Change" note).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionWorkflowView {
    pub root: String,
    pub branch: Option<String>,
    pub profile: Option<WorkflowProfileView>,
    pub ticket: Option<TicketView>,
    #[specta(optional)]
    pub source: Option<WorkflowSourceView>,
    /// The preset in effect (set in the app or detected), if the profile is one.
    #[specta(optional)]
    pub preset: Option<WorkflowPresetView>,
    /// The feature folder in use, when the profile has `{feature}`.
    #[specta(optional)]
    pub feature: Option<String>,
    /// The ticket folders the branch changed, most recently modified first, when the branch
    /// itself names no ticket folder (the first is the ticket unless one was picked); absent
    /// otherwise. Two or more: the Artifacts header offers a picker.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[specta(optional)]
    pub ticket_candidates: Vec<String>,
}
