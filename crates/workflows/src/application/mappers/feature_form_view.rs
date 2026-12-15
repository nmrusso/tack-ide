use serde::Serialize;

use crate::application::mappers::feature_source_view::FeatureSourceView;
use crate::domain::types::feature_source::FeatureSource;
use crate::domain::types::profile_document::FeatureSection;

/// Where the feature folders are (`{feature}`) and how one is picked, as the settings form shows
/// it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FeatureFormView {
    /// The folder holding one folder per feature, relative to the root (`specs`).
    pub dir: String,
    pub from: FeatureSourceView,
}

impl From<&FeatureSection> for FeatureFormView {
    fn from(section: &FeatureSection) -> Self {
        Self {
            dir: section.dir.clone(),
            from: section
                .from
                .as_deref()
                .and_then(FeatureSource::from_name)
                .unwrap_or_default()
                .into(),
        }
    }
}
