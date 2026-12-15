use serde::Serialize;

/// Whose processes a row measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ResourceRowKindView {
    Session,
    Terminal,
    App,
}
