//! The label of a preview's webview: `preview-<id>`. The `preview` capability grants exactly
//! these webviews the `pick` command, so the label is what ties a `pick` call to its preview.

use crate::domain::model::preview::PreviewId;

/// Every preview webview's label starts with this.
pub(crate) const PREFIX: &str = "preview-";

/// The label of preview `id`'s webview.
pub(crate) fn of(id: PreviewId) -> String {
    format!("{PREFIX}{id}")
}

/// The preview id a webview label names (`None`: not a preview's).
pub(crate) fn preview_id(label: &str) -> Option<String> {
    label
        .strip_prefix(PREFIX)
        .filter(|id| PreviewId::parse(id).is_ok())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preview_label_names_its_preview() {
        let id = PreviewId::new();
        assert_eq!(preview_id(&of(id)), Some(id.to_string()));
    }

    #[test]
    fn other_labels_name_no_preview() {
        assert_eq!(preview_id("main"), None);
        assert_eq!(preview_id("preview-not-an-id"), None);
    }
}
