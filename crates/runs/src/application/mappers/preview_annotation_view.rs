use std::path::PathBuf;

use serde::Deserialize;

use crate::domain::types::annotation_parts::AnnotationParts;

/// One annotation to send: a snapshot the app saved, the page, what was marked and a note.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PreviewAnnotationView {
    /// A snapshot path the app returned (`capturePreview`, `preview-picked`).
    pub image_path: Option<String>,
    pub url: Option<String>,
    pub selector: Option<String>,
    /// CSS pixels.
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub source: Option<String>,
    pub note: Option<String>,
}

impl PreviewAnnotationView {
    pub(crate) fn into_parts(self) -> AnnotationParts {
        AnnotationParts {
            image: self.image_path.map(PathBuf::from),
            url: self.url,
            selector: self.selector,
            size: self.width.zip(self.height),
            source: self.source,
            note: self.note,
        }
    }
}
