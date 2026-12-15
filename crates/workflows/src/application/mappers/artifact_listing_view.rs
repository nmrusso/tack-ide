use serde::Serialize;

use crate::application::mappers::artifact_view::ArtifactView;

/// The profile's artifacts for a session's location.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactListingView {
    pub artifacts: Vec<ArtifactView>,
    /// The repository has more than one listing holds: some files are missing from it, or listed
    /// without their progress.
    pub is_cut: bool,
}
