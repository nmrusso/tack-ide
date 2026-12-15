use serde::Serialize;

use crate::domain::model::frontmatter::Frontmatter;

/// One frontmatter key and its value as text (lists joined with `, `).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FrontmatterEntryView {
    pub key: String,
    pub value: String,
}

impl FrontmatterEntryView {
    /// Every entry of `frontmatter`, in the file's order.
    pub(crate) fn all(frontmatter: &Frontmatter) -> Vec<Self> {
        frontmatter
            .entries()
            .iter()
            .map(|(key, value)| Self {
                key: key.clone(),
                value: value.clone(),
            })
            .collect()
    }
}
