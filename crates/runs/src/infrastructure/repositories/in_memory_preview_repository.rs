use std::sync::Mutex;

use shared::MutexExt;

use crate::domain::model::preview::{Preview, PreviewId};
use crate::domain::repositories::preview_repository::PreviewRepository;

/// The open previews, in memory, oldest first.
#[derive(Default)]
pub(crate) struct InMemoryPreviewRepository {
    previews: Mutex<Vec<Preview>>,
}

impl PreviewRepository for InMemoryPreviewRepository {
    fn save(&self, preview: Preview) {
        let mut previews = self.previews.lock_unpoisoned();
        match previews.iter_mut().find(|saved| saved.id() == preview.id()) {
            Some(saved) => *saved = preview,
            None => previews.push(preview),
        }
    }

    fn find(&self, id: PreviewId) -> Option<Preview> {
        self.previews
            .lock_unpoisoned()
            .iter()
            .find(|preview| preview.id() == id)
            .cloned()
    }

    fn list(&self) -> Vec<Preview> {
        self.previews.lock_unpoisoned().clone()
    }

    fn remove(&self, id: PreviewId) -> Option<Preview> {
        let mut previews = self.previews.lock_unpoisoned();
        let index = previews.iter().position(|preview| preview.id() == id)?;
        Some(previews.remove(index))
    }
}
