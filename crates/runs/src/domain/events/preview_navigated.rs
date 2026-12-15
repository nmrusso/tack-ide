use crate::domain::model::preview::PreviewId;

/// A preview's page changed (a load, a link, `pushState`, back/forward) or got a new title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewNavigated {
    pub preview_id: PreviewId,
    pub url: String,
    pub title: Option<String>,
    pub can_go_back: bool,
    pub can_go_forward: bool,
}
