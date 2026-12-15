use serde::Serialize;

use crate::application::mappers::frontmatter_entry_view::FrontmatterEntryView;

/// A listed item's file, to render: its frontmatter (shown as a table) and its Markdown body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CatalogDocumentView {
    pub path: String,
    pub frontmatter: Vec<FrontmatterEntryView>,
    /// The Markdown after the frontmatter (the whole file when it has none).
    pub body: String,
}
