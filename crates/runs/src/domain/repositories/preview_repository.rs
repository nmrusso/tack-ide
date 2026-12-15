use crate::domain::model::preview::{Preview, PreviewId};

/// The open previews (in memory: they live as long as their webviews).
pub trait PreviewRepository: Send + Sync {
    fn save(&self, preview: Preview);

    fn find(&self, id: PreviewId) -> Option<Preview>;

    /// Every open preview, oldest first.
    fn list(&self) -> Vec<Preview>;

    fn remove(&self, id: PreviewId) -> Option<Preview>;
}
