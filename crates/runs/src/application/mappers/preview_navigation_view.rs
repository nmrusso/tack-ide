use serde::Deserialize;

/// Where to take a preview.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PreviewNavigationView {
    /// A loopback URL typed in the URL bar.
    Url {
        url: String,
    },
    Back,
    Forward,
    Reload,
}
