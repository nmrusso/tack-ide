use serde::{Deserialize, Serialize};

use crate::domain::model::artifact_kind::ArtifactKind;

/// How the UI shows an artifact: a rendered document or a task list (also how the settings form
/// declares one).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ArtifactKindView {
    Doc,
    Tasks,
}

impl From<&ArtifactKind> for ArtifactKindView {
    fn from(kind: &ArtifactKind) -> Self {
        match kind {
            ArtifactKind::Doc => Self::Doc,
            ArtifactKind::Tasks(_) => Self::Tasks,
        }
    }
}
