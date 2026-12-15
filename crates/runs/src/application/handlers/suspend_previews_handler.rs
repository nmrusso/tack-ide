use crate::application::commands::suspend_previews_command::SuspendPreviewsCommand;
use crate::application::services::previews::Previews;

/// Hides every preview while an overlay is open; afterwards shows again the visible ones.
#[derive(Clone)]
pub struct SuspendPreviewsHandler {
    previews: Previews,
}

impl SuspendPreviewsHandler {
    pub(crate) fn new(previews: Previews) -> Self {
        Self { previews }
    }

    pub fn handle(&self, command: SuspendPreviewsCommand) {
        self.previews.change(|tx| {
            tx.set_suspended(command.suspended);
            for preview in tx.list() {
                let shows = preview.shows(command.suspended);
                if let Err(error) = self.previews.host().set_visible(preview.id(), shows) {
                    tracing::warn!(preview_id = %preview.id(), error = %shared::error_chain(&error), "preview not shown or hidden");
                }
            }
        });
    }
}
