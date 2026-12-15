use crate::application::commands::set_preview_visible_command::SetPreviewVisibleCommand;
use crate::application::services::previews::Previews;
use crate::application::validations::ids::preview_id;
use crate::domain::types::run_error::RunError;

/// Shows or hides a preview (it stays hidden while previews are suspended).
#[derive(Clone)]
pub struct SetPreviewVisibleHandler {
    previews: Previews,
}

impl SetPreviewVisibleHandler {
    pub(crate) fn new(previews: Previews) -> Self {
        Self { previews }
    }

    pub fn handle(&self, command: SetPreviewVisibleCommand) -> Result<(), RunError> {
        let id = preview_id(&command.preview_id)?;
        self.previews.change(|tx| {
            let mut preview = tx.find(id)?;
            preview.set_visible(command.visible);
            self.previews
                .host()
                .set_visible(id, preview.shows(tx.is_suspended()))?;
            tx.save(preview);
            Ok(())
        })
    }
}
