/// The folders, or the files, of a folder.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FolderListing {
    /// Their names, sorted.
    pub names: Vec<String>,
    /// How many entries of any kind were read to find them.
    pub entries: usize,
}
