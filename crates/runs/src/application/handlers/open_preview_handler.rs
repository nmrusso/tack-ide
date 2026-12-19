use std::sync::Arc;

use crate::application::commands::open_preview_command::OpenPreviewCommand;
use crate::application::mappers::preview_view::PreviewView;
use crate::application::ports::preview_files::PreviewFiles;
use crate::application::services::previews::Previews;
use crate::application::services::run_registry::RunRegistry;
use crate::application::validations::ids::run_id;
use crate::application::validations::worktree_path::worktree_path;
use crate::domain::model::preview::{Preview, PreviewId};
use crate::domain::model::preview_url::PreviewUrl;
use crate::domain::model::run::Run;
use crate::domain::types::preview_spec::PreviewSpec;
use crate::domain::types::run_error::RunError;

/// Opens a preview on a run's URL (or a loopback URL) at a place of the window, with its
/// worktree's profile. A run already shown in a preview gets that one back (moved and shown as
/// asked). Never the app's own origin. Blocking (the window creates the view).
#[derive(Clone)]
pub struct OpenPreviewHandler {
    previews: Previews,
    registry: RunRegistry,
    files: Arc<dyn PreviewFiles>,
}

impl OpenPreviewHandler {
    pub(crate) fn new(
        previews: Previews,
        registry: RunRegistry,
        files: Arc<dyn PreviewFiles>,
    ) -> Self {
        Self {
            previews,
            registry,
            files,
        }
    }

    pub fn handle(&self, command: OpenPreviewCommand) -> Result<PreviewView, RunError> {
        let bounds = command.bounds.to_rect()?;
        let run = command
            .run_id
            .as_deref()
            .map(run_id)
            .transpose()?
            .map(|id| self.registry.read(|tx| tx.find(id)))
            .transpose()?;
        let worktree = match (&command.worktree, &run) {
            (Some(worktree), _) => Some(worktree_path(worktree)?),
            (None, Some(run)) => Some(run.worktree().to_path_buf()),
            (None, None) => None,
        };
        let url_text = command
            .url
            .clone()
            .or_else(|| run.as_ref().and_then(|run| run.url().map(str::to_owned)))
            .ok_or_else(|| RunError::UrlRefused {
                url: String::new(),
                reason: "the run announced no URL yet".to_owned(),
            })?;
        let url = PreviewUrl::parse(&url_text, self.previews.guard())?;

        self.previews.change(|tx| {
            let suspended = tx.is_suspended();
            if let Some(run) = &run
                && let Some(mut preview) = tx
                    .list()
                    .into_iter()
                    .find(|preview| preview.shows_run(run.id()))
            {
                preview.move_to(bounds);
                preview.set_visible(command.visible);
                self.previews.host().set_bounds(preview.id(), bounds)?;
                self.previews
                    .host()
                    .set_visible(preview.id(), preview.shows(suspended))?;
                let view = PreviewView::of(&preview, self.previews.host().takes_snapshots());
                tx.save(preview);
                return Ok(view);
            }
            let preview = Preview::opened(
                PreviewId::new(),
                worktree,
                run.as_ref().map(Run::id),
                url,
                bounds,
                command.visible,
            );
            self.previews.host().open(&PreviewSpec {
                id: preview.id(),
                url: preview.url().clone(),
                profile_dir: self.files.profile_dir(preview.worktree()),
                bounds,
                visible: preview.shows(suspended),
                guard: self.previews.guard().clone(),
            })?;
            tracing::info!(preview_id = %preview.id(), url = %preview.url(), "preview opened");
            let view = PreviewView::of(&preview, self.previews.host().takes_snapshots());
            tx.save(preview);
            Ok(view)
        })
    }
}
