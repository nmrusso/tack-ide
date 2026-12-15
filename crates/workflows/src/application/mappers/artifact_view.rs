use serde::Serialize;

use crate::application::mappers::artifact_file_view::ArtifactFileView;
use crate::application::mappers::artifact_kind_view::ArtifactKindView;

/// An artifact of the profile for a session's location.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactView {
    pub id: String,
    pub label: String,
    pub kind: ArtifactKindView,
    /// A `path` artifact has exactly one entry (possibly not existing yet); a `glob` artifact one
    /// per matching file not claimed by a `path` artifact.
    pub files: Vec<ArtifactFileView>,
    /// The variable (`ticket`, `branch`, `session_name`) that has no value here, leaving the
    /// artifact without files.
    pub missing_variable: Option<String>,
}
