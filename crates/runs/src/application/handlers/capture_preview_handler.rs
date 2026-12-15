use crate::application::commands::capture_preview_command::CapturePreviewCommand;
use crate::application::mappers::preview_snapshot_view::PreviewSnapshotView;
use crate::application::mappers::snapshot_area_view::SnapshotAreaView;
use crate::application::services::preview_snapshots::PreviewSnapshots;
use crate::application::services::previews::Previews;
use crate::application::validations::ids::preview_id;
use crate::domain::types::run_error::RunError;
use crate::domain::types::snapshot_area::SnapshotArea;

/// Takes a PNG of a preview natively and saves it under the app's data folder. Blocking.
#[derive(Clone)]
pub struct CapturePreviewHandler {
    previews: Previews,
    snapshots: PreviewSnapshots,
}

impl CapturePreviewHandler {
    pub(crate) fn new(previews: Previews, snapshots: PreviewSnapshots) -> Self {
        Self {
            previews,
            snapshots,
        }
    }

    pub fn handle(&self, command: CapturePreviewCommand) -> Result<PreviewSnapshotView, RunError> {
        let id = preview_id(&command.preview_id)?;
        let area = match command.area {
            SnapshotAreaView::Visible => SnapshotArea::Visible,
            SnapshotAreaView::FullPage => SnapshotArea::FullPage,
            SnapshotAreaView::Region { rect } => {
                let rect = rect.to_rect()?;
                if rect.is_empty() {
                    return Err(RunError::InvalidPick("an empty region".to_owned()));
                }
                SnapshotArea::Region(rect)
            }
        };
        self.previews.read(|tx| tx.find(id))?;
        let path = self.snapshots.take(id, area)?;
        Ok(PreviewSnapshotView::of(&path))
    }
}
