use serde::{Deserialize, Serialize};

use crate::domain::types::feature_source::FeatureSource;

/// How the feature folder is picked: `branch` (the folder named like the branch, else the most
/// recently changed one) or `latest` (always the most recently changed one).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum FeatureSourceView {
    Branch,
    Latest,
}

impl From<FeatureSource> for FeatureSourceView {
    fn from(source: FeatureSource) -> Self {
        match source {
            FeatureSource::Branch => Self::Branch,
            FeatureSource::Latest => Self::Latest,
        }
    }
}

impl From<FeatureSourceView> for FeatureSource {
    fn from(source: FeatureSourceView) -> Self {
        match source {
            FeatureSourceView::Branch => Self::Branch,
            FeatureSourceView::Latest => Self::Latest,
        }
    }
}
