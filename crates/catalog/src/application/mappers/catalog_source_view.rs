use serde::Serialize;

use crate::domain::types::catalog_source::CatalogSource;

/// Where an item is defined: `{ kind: "project" | "user" | "codex" }` or
/// `{ kind: "plugin", name }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CatalogSourceView {
    /// The working tree's own `.claude/`.
    Project,
    /// `~/.claude/`.
    User,
    /// An enabled Claude Code plugin.
    Plugin { name: String },
    /// `~/.codex/` and the project's `AGENTS.md`.
    Codex,
}

impl From<&CatalogSource> for CatalogSourceView {
    fn from(source: &CatalogSource) -> Self {
        match source {
            CatalogSource::Project => Self::Project,
            CatalogSource::User => Self::User,
            CatalogSource::Plugin(name) => Self::Plugin { name: name.clone() },
            CatalogSource::Codex => Self::Codex,
        }
    }
}
