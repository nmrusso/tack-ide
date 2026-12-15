use crate::application::commands::close_preview_command::ClosePreviewCommand;
use crate::application::services::previews::Previews;
use crate::application::validations::ids::preview_id;
use crate::domain::types::run_error::RunError;

/// Closes a preview's view.
#[derive(Clone)]
pub struct ClosePreviewHandler {
    previews: Previews,
}

impl ClosePreviewHandler {
    pub(crate) fn new(previews: Previews) -> Self {
        Self { previews }
    }

    pub fn handle(&self, command: ClosePreviewCommand) -> Result<(), RunError> {
        let id = preview_id(&command.preview_id)?;
        self.previews.change(|tx| {
            tx.find(id)?;
            tx.remove(id);
            self.previews.host().close(id)
        })
    }
}
