use std::path::PathBuf;
use std::sync::Arc;

use crate::application::ports::preview_files::PreviewFiles;
use crate::application::ports::preview_host::PreviewHost;
use crate::domain::model::preview::PreviewId;
use crate::domain::types::run_error::RunError;
use crate::domain::types::snapshot_area::SnapshotArea;

/// Takes a preview's snapshot natively and saves it as a PNG under the app's data folder.
#[derive(Clone)]
pub(crate) struct PreviewSnapshots {
    host: Arc<dyn PreviewHost>,
    files: Arc<dyn PreviewFiles>,
}

impl PreviewSnapshots {
    pub(crate) fn new(host: Arc<dyn PreviewHost>, files: Arc<dyn PreviewFiles>) -> Self {
        Self { host, files }
    }

    /// Whether snapshots can be taken here at all (the host's).
    pub(crate) fn available(&self) -> bool {
        self.host.takes_snapshots()
    }

    /// The saved file's path. Blocking.
    pub(crate) fn take(&self, id: PreviewId, area: SnapshotArea) -> Result<PathBuf, RunError> {
        let png = self.host.snapshot(id, area)?;
        self.files.save_snapshot(&png)
    }
}
