use serde::Serialize;

use crate::application::mappers::artifact_kind_view::ArtifactKindView;
use crate::application::mappers::task_markers_form_view::TaskMarkersFormView;
use crate::domain::types::profile_document::ArtifactSection;

/// One artifact as the settings form shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactFormView {
    pub id: String,
    /// The profile's label, else the id.
    pub label: String,
    /// Relative path with `{ticket}`, `{branch}`, `{session_name}`, `{feature}`; a glob when
    /// `isGlob`.
    pub pattern: String,
    pub is_glob: bool,
    pub kind: ArtifactKindView,
    /// For `tasks` (the defaults where the profile gives none); `None` for `doc`.
    pub markers: Option<TaskMarkersFormView>,
}

impl From<&ArtifactSection> for ArtifactFormView {
    fn from(section: &ArtifactSection) -> Self {
        let tasks = section.kind == "tasks";
        Self {
            id: section.id.clone(),
            label: section.label.clone().unwrap_or_else(|| section.id.clone()),
            pattern: section
                .path
                .clone()
                .or_else(|| section.glob.clone())
                .unwrap_or_default(),
            is_glob: section.path.is_none() && section.glob.is_some(),
            kind: if tasks {
                ArtifactKindView::Tasks
            } else {
                ArtifactKindView::Doc
            },
            markers: tasks.then(|| TaskMarkersFormView::from(section.tasks.as_ref())),
        }
    }
}
