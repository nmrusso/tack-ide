use crate::domain::types::usage_owner::UsageOwner;

/// A row to measure: its owner and the pid at the root of its process tree (`None`: nothing runs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerRoot {
    pub owner: UsageOwner,
    pub pid: Option<u32>,
}
