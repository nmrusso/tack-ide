use crate::application::commands::set_preview_bounds_command::SetPreviewBoundsCommand;
use crate::application::services::previews::Previews;
use crate::application::validations::ids::preview_id;
use crate::domain::types::run_error::RunError;

/// Moves a preview to its slot's rect.
#[derive(Clone)]
pub struct SetPreviewBoundsHandler {
    previews: Previews,
}

impl SetPreviewBoundsHandler {
    pub(crate) fn new(previews: Previews) -> Self {
        Self { previews }
    }

    pub fn handle(&self, command: SetPreviewBoundsCommand) -> Result<(), RunError> {
        let id = preview_id(&command.preview_id)?;
        let bounds = command.bounds.to_rect()?;
        self.previews.change(|tx| {
            let mut preview = tx.find(id)?;
            preview.move_to(bounds);
            self.previews.host().set_bounds(id, bounds)?;
            tx.save(preview);
            Ok(())
        })
    }
}
