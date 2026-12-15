use crate::application::commands::start_preview_picking_command::StartPreviewPickingCommand;
use crate::application::services::previews::Previews;
use crate::application::validations::ids::preview_id;
use crate::domain::types::pick_mode::PickMode;
use crate::domain::types::run_error::RunError;

/// Turns on Element or Capture mode in a preview's page. Only then does a pick it sends count.
#[derive(Clone)]
pub struct StartPreviewPickingHandler {
    previews: Previews,
}

impl StartPreviewPickingHandler {
    pub(crate) fn new(previews: Previews) -> Self {
        Self { previews }
    }

    pub fn handle(&self, command: StartPreviewPickingCommand) -> Result<(), RunError> {
        let id = preview_id(&command.preview_id)?;
        let mode = PickMode::from(command.mode);
        self.previews.change(|tx| {
            let mut preview = tx.find(id)?;
            self.previews.host().start_picking(id, mode)?;
            preview.start_picking(mode);
            tx.save(preview);
            Ok(())
        })
    }
}
