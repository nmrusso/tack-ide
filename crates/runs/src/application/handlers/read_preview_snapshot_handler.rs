use std::path::Path;
use std::sync::Arc;

use crate::application::mappers::png_data_url::png_data_url;
use crate::application::ports::preview_files::PreviewFiles;
use crate::application::queries::read_preview_snapshot_query::ReadPreviewSnapshotQuery;
use crate::domain::types::run_error::RunError;

/// A snapshot the app saved, as a `data:` URL (only those: any other path is refused).
#[derive(Clone)]
pub struct ReadPreviewSnapshotHandler {
    files: Arc<dyn PreviewFiles>,
}

impl ReadPreviewSnapshotHandler {
    pub(crate) fn new(files: Arc<dyn PreviewFiles>) -> Self {
        Self { files }
    }

    pub fn handle(&self, query: ReadPreviewSnapshotQuery) -> Result<String, RunError> {
        let png = self.files.read_snapshot(Path::new(&query.path))?;
        Ok(png_data_url(&png))
    }
}
