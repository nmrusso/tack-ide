use serde::Deserialize;

/// How the ticket comes from the branch, as the settings form sends it: a regex (its `id`
/// group, or the whole match) and an optional link with `{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TicketDraft {
    pub from_branch: String,
    pub url: Option<String>,
}
