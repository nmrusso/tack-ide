use serde::Serialize;

use crate::domain::types::process_usage::ProcessUsage;

/// One of a row's busiest processes: its name (`comm`), pid, CPU (share of the whole machine,
/// 0–100, `null` before there is anything to compare with) and memory in bytes.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ProcessUsageView {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: Option<f64>,
    /// Bytes (far below 2^53: a plain number).
    #[specta(type = specta_typescript::Number)]
    pub memory_bytes: u64,
}

impl From<&ProcessUsage> for ProcessUsageView {
    fn from(process: &ProcessUsage) -> Self {
        Self {
            pid: process.pid,
            name: process.name.clone(),
            cpu_percent: process.cpu_percent,
            memory_bytes: process.memory_bytes,
        }
    }
}
