use crate::domain::model::preview_url::PreviewUrl;

/// Where a preview goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewNavigation {
    To(PreviewUrl),
    Back,
    Forward,
    Reload,
}
