/// Who owns a file and how many names (hard links) it has: what decides how it is saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileOwnership {
    pub uid: u32,
    pub gid: u32,
    pub links: u64,
}
