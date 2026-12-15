/// A moment inside a file operation at which another process could change the tree under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationStep {
    /// The path was checked against the root; nothing is open yet.
    PathChecked,
    /// A folder the operation acts in is open.
    FolderOpened,
    /// A copy created a folder it has not opened yet.
    FolderCreated,
}
