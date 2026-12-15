use crate::domain::types::process_usage::ProcessUsage;
use crate::domain::types::usage_owner::UsageOwner;

/// What one owner's processes use together, with its busiest processes (`top`, at most
/// `ResourceUsage::TOP`).
#[derive(Debug, Clone, PartialEq)]
pub struct UsageRow {
    pub owner: UsageOwner,
    pub cpu_percent: Option<f64>,
    pub memory_bytes: u64,
    pub process_count: u32,
    pub top: Vec<ProcessUsage>,
}
