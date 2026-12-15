use serde::Serialize;

use crate::application::mappers::catalog_item_kind_view::CatalogItemKindView;
use crate::application::mappers::catalog_source_view::CatalogSourceView;
use crate::application::mappers::frontmatter_entry_view::FrontmatterEntryView;
use crate::application::mappers::shadowing_view::ShadowingView;
use crate::domain::model::catalog_item::CatalogItem;

/// A skill, command, agent, Codex prompt or `AGENTS.md`, as the catalog lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CatalogItemView {
    pub kind: CatalogItemKindView,
    /// The item's own name (`review`).
    pub name: String,
    /// The name it is invoked by: `<plugin>:<name>` for a plugin's, `prompts:<name>` for a Codex
    /// prompt, else `name`.
    pub qualified_name: String,
    /// The frontmatter's `description`, else the file's first line (shortened).
    pub description: String,
    pub source: CatalogSourceView,
    /// Absolute path of the file (a skill's `SKILL.md`); its identity, and what
    /// `read_catalog_item` takes.
    pub path: String,
    /// The frontmatter, in the file's order.
    pub frontmatter: Vec<FrontmatterEntryView>,
    /// What to type into the session to use it, ready for arguments and never submitted:
    /// `"/review "`, `"/slack:standup "`, `"/prompts:draft "` (Codex), `"$imagegen "` (Codex
    /// skill). `null` for agents (ask for them in a prompt), `AGENTS.md`, and skills hidden
    /// from users (`user-invocable: false`).
    pub invocation: Option<String>,
    /// Another definition of the same name wins over this one (e.g. the project's over the
    /// user's); `null` when this one is used.
    pub shadowed_by: Option<ShadowingView>,
}

impl From<&CatalogItem> for CatalogItemView {
    fn from(item: &CatalogItem) -> Self {
        Self {
            kind: item.kind().into(),
            name: item.name().to_owned(),
            qualified_name: item.qualified_name().to_owned(),
            description: item.description().to_owned(),
            source: item.source().into(),
            path: item.path().display().to_string(),
            frontmatter: FrontmatterEntryView::all(item.frontmatter()),
            invocation: item.invocation(),
            shadowed_by: item.shadowed_by().map(ShadowingView::from),
        }
    }
}
