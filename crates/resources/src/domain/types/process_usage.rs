/// What one process uses: CPU as a share of the whole machine (`100.0` = every core busy all
/// the time; `None` when there is nothing to compare with yet) and memory in bytes (PSS, or RSS where PSS
/// cannot be read).
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessUsage {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: Option<f64>,
    pub memory_bytes: u64,
}
