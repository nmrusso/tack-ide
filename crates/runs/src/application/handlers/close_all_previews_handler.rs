use crate::application::commands::close_all_previews_command::CloseAllPreviewsCommand;
use crate::application::services::previews::Previews;

/// Closes every preview's view. How many were open.
#[derive(Clone)]
pub struct CloseAllPreviewsHandler {
    previews: Previews,
}

impl CloseAllPreviewsHandler {
    pub(crate) fn new(previews: Previews) -> Self {
        Self { previews }
    }

    pub fn handle(&self, _command: CloseAllPreviewsCommand) -> usize {
        self.previews.change(|tx| {
            let open = tx.list();
            for preview in &open {
                tx.remove(preview.id());
                if let Err(error) = self.previews.host().close(preview.id()) {
                    tracing::warn!(preview_id = %preview.id(), error = %shared::error_chain(&error), "preview not closed");
                }
            }
            open.len()
        })
    }
}
