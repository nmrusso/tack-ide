use crate::domain::types::usage_owner::UsageOwner;

/// The processes of one owner at a sample (its tree), by pid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessGroup {
    pub owner: UsageOwner,
    pub pids: Vec<u32>,
}
