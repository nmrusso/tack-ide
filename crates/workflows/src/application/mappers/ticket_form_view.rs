use serde::Serialize;

use crate::domain::types::profile_document::TicketSection;

/// How the ticket comes from the branch, as the settings form shows it: a regex (its `id`
/// group, or the whole match) and an optional link with `{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TicketFormView {
    pub from_branch: String,
    pub url: Option<String>,
}

impl From<&TicketSection> for TicketFormView {
    fn from(section: &TicketSection) -> Self {
        Self {
            from_branch: section.from_branch.clone(),
            url: section.url.clone(),
        }
    }
}
