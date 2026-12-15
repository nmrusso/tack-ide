/// How a run of lines of a file on disk differs from `HEAD`, as the editor gutter marks it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineChangeKind {
    /// Lines that were not there.
    Added,
    /// Lines that replace others.
    Modified,
    /// Lines were removed after this one (a single-line marker).
    Deleted,
}
