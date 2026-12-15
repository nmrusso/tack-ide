use std::path::PathBuf;

/// Why a program could not be resolved.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ResolveError {
    /// Not valid UTF-8: rejected rather than corrupted, because a resolved program is shown and
    /// stored as text.
    #[error("the program path `{}` is not valid UTF-8", .0.display())]
    NotUtf8(PathBuf),
    /// No executable of that name on the search path.
    #[error("`{0}` is not on the search path")]
    NotFound(String),
}
