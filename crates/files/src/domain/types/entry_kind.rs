/// What an entry of the tree is. A symlink is the kind of what it points to (a broken link is a
/// `File`); whether it is a link is a separate flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntryKind {
    File,
    Directory,
}
