use std::ffi::OsStr;
use std::path::Path;

use serde::Serialize;

use crate::application::mappers::document_kind_view::DocumentKindView;
use crate::application::mappers::document_origin_view::DocumentOriginView;
use crate::domain::model::document::Document;

/// A document of a session, as the UI lists it. Times are ms since the Unix epoch.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DocumentView {
    /// Absolute and resolved: what the other document commands take.
    pub path: String,
    pub name: String,
    /// The folder it is in.
    pub folder: String,
    pub kind: DocumentKindView,
    pub origin: DocumentOriginView,
    pub first_at: f64,
    pub last_at: f64,
    /// It is no longer there (or a link took its place): it cannot be opened.
    pub missing: bool,
}

impl DocumentView {
    pub(crate) fn new(document: &Document, missing: bool) -> Self {
        let path = document.path();
        Self {
            path: path.display().to_string(),
            name: path
                .file_name()
                .map(OsStr::to_string_lossy)
                .unwrap_or_default()
                .into_owned(),
            folder: path
                .parent()
                .map(Path::display)
                .map(|folder| folder.to_string())
                .unwrap_or_default(),
            kind: document.kind().into(),
            origin: document.origin().into(),
            first_at: document.first_at().as_ui_millis(),
            last_at: document.last_at().as_ui_millis(),
            missing,
        }
    }
}
