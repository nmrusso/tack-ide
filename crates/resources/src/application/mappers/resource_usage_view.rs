use serde::Serialize;

use crate::application::mappers::resource_detail_view::ResourceDetailView;
use crate::application::mappers::resource_row_view::ResourceRowView;
use crate::application::mappers::resource_totals_view::ResourceTotalsView;
use crate::domain::model::resource_usage::ResourceUsage;

/// One sample: its rows (sessions in tab order, then terminals, then the app; none for a
/// `totals` sample), the totals, when it was taken (ms since the epoch) and how many CPUs the
/// percentages are a share of (`cpuPercent` is of the whole machine, 0–100; `cpuPercent / 100 ×
/// cpuCount` is how many cores that is).
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResourceUsageView {
    pub detail: ResourceDetailView,
    pub sampled_at: f64,
    pub cpu_count: u32,
    pub rows: Vec<ResourceRowView>,
    pub totals: ResourceTotalsView,
}

impl From<&ResourceUsage> for ResourceUsageView {
    fn from(usage: &ResourceUsage) -> Self {
        Self {
            detail: usage.detail.into(),
            // Milliseconds since the epoch fit an f64 exactly.
            sampled_at: usage.sampled_at.as_millis() as f64,
            cpu_count: usage.cpu_count,
            rows: usage.rows.iter().map(ResourceRowView::from).collect(),
            totals: (&usage.totals).into(),
        }
    }
}
