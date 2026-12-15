use serde::Deserialize;

use crate::application::mappers::feature_source_view::FeatureSourceView;

/// Where the feature folders are (`{feature}`) and how one is picked, as the settings form
/// sends it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FeatureDraft {
    /// The folder holding one folder per feature, relative to the root (`specs`).
    pub dir: String,
    pub from: FeatureSourceView,
}
