use crate::application::commands::stop_preview_picking_command::StopPreviewPickingCommand;
use crate::application::services::previews::Previews;
use crate::application::validations::ids::preview_id;
use crate::domain::types::run_error::RunError;

/// Back to navigation in a preview's page.
#[derive(Clone)]
pub struct StopPreviewPickingHandler {
    previews: Previews,
}

impl StopPreviewPickingHandler {
    pub(crate) fn new(previews: Previews) -> Self {
        Self { previews }
    }

    pub fn handle(&self, command: StopPreviewPickingCommand) -> Result<(), RunError> {
        let id = preview_id(&command.preview_id)?;
        self.previews.change(|tx| {
            let mut preview = tx.find(id)?;
            preview.stop_picking();
            tx.save(preview);
            self.previews.host().stop_picking(id)
        })
    }
}
