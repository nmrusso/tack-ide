use serde::Serialize;

use crate::domain::types::location_source::LocationSource;

/// `LocationSource` for the UI: `{ kind: "launched" }`, `{ kind: "restored" }`,
/// `{ kind: "agent", tool }` (its main agent moved it; `tool` the hook was about, e.g. `"Bash"`
/// after a `cd`, `"EnterWorktree"`, `"ExitWorktree"`, or `null`) or
/// `{ kind: "processDirectory" }` (its CLI's process folder, Codex).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum LocationSourceView {
    Launched,
    Restored,
    Agent { tool: Option<String> },
    ProcessDirectory,
}

impl From<&LocationSource> for LocationSourceView {
    fn from(source: &LocationSource) -> Self {
        match source {
            LocationSource::Launched => Self::Launched,
            LocationSource::Restored => Self::Restored,
            LocationSource::Agent { tool } => Self::Agent { tool: tool.clone() },
            LocationSource::ProcessDirectory => Self::ProcessDirectory,
        }
    }
}
