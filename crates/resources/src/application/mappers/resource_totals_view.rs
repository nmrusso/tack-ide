use serde::Serialize;

use crate::domain::types::usage_totals::UsageTotals;

/// The app's whole footprint: every session, terminal and the app itself together.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResourceTotalsView {
    pub cpu_percent: Option<f64>,
    /// Bytes (far below 2^53: a plain number).
    #[specta(type = specta_typescript::Number)]
    pub memory_bytes: u64,
    pub process_count: u32,
}

impl From<&UsageTotals> for ResourceTotalsView {
    fn from(totals: &UsageTotals) -> Self {
        Self {
            cpu_percent: totals.cpu_percent,
            memory_bytes: totals.memory_bytes,
            process_count: totals.process_count,
        }
    }
}
