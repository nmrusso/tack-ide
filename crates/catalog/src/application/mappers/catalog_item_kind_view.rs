use serde::Serialize;

use crate::domain::types::catalog_item_kind::CatalogItemKind;

/// What an item is: `"skill" | "command" | "agent" | "prompt" | "instructions"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum CatalogItemKindView {
    Skill,
    Command,
    Agent,
    /// A Codex custom prompt.
    Prompt,
    /// A project's `AGENTS.md`.
    Instructions,
}

impl From<CatalogItemKind> for CatalogItemKindView {
    fn from(kind: CatalogItemKind) -> Self {
        match kind {
            CatalogItemKind::Skill => Self::Skill,
            CatalogItemKind::Command => Self::Command,
            CatalogItemKind::Agent => Self::Agent,
            CatalogItemKind::Prompt => Self::Prompt,
            CatalogItemKind::Instructions => Self::Instructions,
        }
    }
}
