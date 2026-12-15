/// What every measured process uses together (the app's whole footprint).
#[derive(Debug, Clone, PartialEq)]
pub struct UsageTotals {
    pub cpu_percent: Option<f64>,
    pub memory_bytes: u64,
    pub process_count: u32,
}
