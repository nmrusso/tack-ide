use serde::Deserialize;

use crate::application::commands::task_markers_draft::TaskMarkersDraft;
use crate::application::mappers::artifact_kind_view::ArtifactKindView;

/// One artifact as the settings form sends it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactDraft {
    /// Stable id; blank = derived from the label.
    pub id: String,
    pub label: String,
    /// Relative path with `{ticket}`, `{branch}`, `{session_name}`, `{feature}`; a glob when
    /// `isGlob` ("everything else": `*` within a folder, `**` across folders).
    pub pattern: String,
    pub is_glob: bool,
    pub kind: ArtifactKindView,
    /// For `tasks`; the defaults (`[ ]`, `[>]`, `[x]`, `[!]`) when absent. Ignored for `doc`.
    pub markers: Option<TaskMarkersDraft>,
}
