use serde::{Deserialize, Serialize};

use crate::domain::types::sample_detail::SampleDetail;

/// `totals`: the app's total only (the button); `full`: every row with its top processes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ResourceDetailView {
    Totals,
    Full,
}

impl From<ResourceDetailView> for SampleDetail {
    fn from(view: ResourceDetailView) -> Self {
        match view {
            ResourceDetailView::Totals => Self::Totals,
            ResourceDetailView::Full => Self::Full,
        }
    }
}

impl From<SampleDetail> for ResourceDetailView {
    fn from(detail: SampleDetail) -> Self {
        match detail {
            SampleDetail::Totals => Self::Totals,
            SampleDetail::Full => Self::Full,
        }
    }
}
