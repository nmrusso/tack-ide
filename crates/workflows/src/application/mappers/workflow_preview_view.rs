use serde::Serialize;

use crate::application::mappers::artifact_view::ArtifactView;
use crate::application::mappers::ticket_view::TicketView;

/// What a profile being edited shows in a working tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowPreviewView {
    pub root: String,
    pub branch: Option<String>,
    pub ticket: Option<TicketView>,
    /// The feature folder in use, when the profile has `{feature}`.
    pub feature: Option<String>,
    pub artifacts: Vec<ArtifactView>,
    /// As in `ArtifactListingView`: there is more than one listing holds.
    pub is_cut: bool,
}
