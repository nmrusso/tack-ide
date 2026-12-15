use std::sync::Arc;

use shared::RootAllowList;

use crate::application::mappers::artifact_document_view::ArtifactDocumentView;
use crate::application::ports::artifact_files::ArtifactFiles;
use crate::application::queries::read_artifact_document_query::ReadArtifactDocumentQuery;
use crate::application::validations::known_root::known_root;
use crate::domain::model::relative_artifact_path::RelativeArtifactPath;
use crate::domain::types::workflow_error::WorkflowError;

/// The text of a document inside a working tree (never outside it).
///
/// Blocking (filesystem): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct ReadArtifactDocumentHandler {
    files: Arc<dyn ArtifactFiles>,
    roots: RootAllowList,
}

impl ReadArtifactDocumentHandler {
    pub(crate) fn new(files: Arc<dyn ArtifactFiles>, roots: RootAllowList) -> Self {
        Self { files, roots }
    }

    pub fn handle(
        &self,
        query: ReadArtifactDocumentQuery,
    ) -> Result<ArtifactDocumentView, WorkflowError> {
        let root = known_root(&query.root, &self.roots)?;
        let path = RelativeArtifactPath::new(&query.path)?;
        let content = self
            .files
            .read_text(&root, &path)?
            .ok_or_else(|| WorkflowError::NotFound(path.as_str().to_owned()))?;
        Ok(ArtifactDocumentView {
            path: path.as_str().to_owned(),
            content,
        })
    }
}
