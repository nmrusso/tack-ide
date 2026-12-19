use std::sync::Arc;

use shared::EventBus;

use crate::application::commands::record_preview_pick_command::RecordPreviewPickCommand;
use crate::application::services::preview_snapshots::PreviewSnapshots;
use crate::application::services::previews::Previews;
use crate::application::validations::ids::preview_id;
use crate::application::validations::pick_payload::pick_payload;
use crate::domain::events::preview_event::PreviewEvent;
use crate::domain::events::preview_picked::PreviewPicked;
use crate::domain::types::run_error::RunError;
use crate::domain::types::snapshot_area::SnapshotArea;

/// A preview's page reported a mark. It counts only while the app turned picking on (a page
/// cannot push marks by itself); it ends the picking, the marked area is captured natively and
/// saved (where the host takes snapshots), and `PreviewPicked` is published (a cancel too).
/// Blocking (captures).
#[derive(Clone)]
pub struct RecordPreviewPickHandler {
    previews: Previews,
    snapshots: PreviewSnapshots,
    events: Arc<dyn EventBus<PreviewEvent>>,
}

impl RecordPreviewPickHandler {
    pub(crate) fn new(
        previews: Previews,
        snapshots: PreviewSnapshots,
        events: Arc<dyn EventBus<PreviewEvent>>,
    ) -> Self {
        Self {
            previews,
            snapshots,
            events,
        }
    }

    pub fn handle(&self, command: RecordPreviewPickCommand) -> Result<(), RunError> {
        let id = preview_id(&command.preview_id)?;
        let pick = pick_payload(&command.payload)?;
        self.previews.change(|tx| {
            let mut preview = tx.find(id)?;
            if !preview.is_picking() {
                return Err(RunError::InvalidPick(
                    "the preview is not picking".to_owned(),
                ));
            }
            preview.stop_picking();
            tx.save(preview);
            Ok(())
        })?;
        let area = pick.area().filter(|_| self.snapshots.available());
        let snapshot = area.and_then(|area| {
            self.snapshots
                .take(id, SnapshotArea::Region(area))
                .inspect_err(|error| tracing::warn!(preview_id = %id, error = %shared::error_chain(error), "pick not captured"))
                .ok()
        });
        self.events.publish(PreviewEvent::Picked(PreviewPicked {
            preview_id: id,
            pick,
            snapshot,
        }));
        Ok(())
    }
}
