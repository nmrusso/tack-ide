use serde::Deserialize;

/// Put open sessions' tabs in a new order: the listed sessions swap among the positions they
/// hold, in the order given; the others keep theirs.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReorderSessionsCommand {
    pub session_ids: Vec<String>,
}
