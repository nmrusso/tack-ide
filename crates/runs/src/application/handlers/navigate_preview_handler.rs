use crate::application::commands::navigate_preview_command::NavigatePreviewCommand;
use crate::application::mappers::preview_navigation_view::PreviewNavigationView;
use crate::application::services::previews::Previews;
use crate::application::validations::ids::preview_id;
use crate::domain::model::preview_url::PreviewUrl;
use crate::domain::types::preview_navigation::PreviewNavigation;
use crate::domain::types::run_error::RunError;

/// Takes a preview to a loopback URL (never the app's own), back, forward, or reloads it.
#[derive(Clone)]
pub struct NavigatePreviewHandler {
    previews: Previews,
}

impl NavigatePreviewHandler {
    pub(crate) fn new(previews: Previews) -> Self {
        Self { previews }
    }

    pub fn handle(&self, command: NavigatePreviewCommand) -> Result<(), RunError> {
        let id = preview_id(&command.preview_id)?;
        let navigation = match command.navigation {
            PreviewNavigationView::Url { url } => {
                PreviewNavigation::To(PreviewUrl::parse(&url, self.previews.guard())?)
            }
            PreviewNavigationView::Back => PreviewNavigation::Back,
            PreviewNavigationView::Forward => PreviewNavigation::Forward,
            PreviewNavigationView::Reload => PreviewNavigation::Reload,
        };
        self.previews.change(|tx| {
            let mut preview = tx.find(id)?;
            self.previews.host().navigate(id, &navigation)?;
            if let PreviewNavigation::To(url) = navigation {
                preview.navigated(url);
                tx.save(preview);
            }
            Ok(())
        })
    }
}
