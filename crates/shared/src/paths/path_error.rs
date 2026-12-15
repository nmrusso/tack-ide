use thiserror::Error;

/// Why a text is not a `RelativePath` or an `AbsolutePath`. Modules map it into their own error
/// (with the text they were given) at the edge where they parse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PathError {
    /// A control character (NUL, a newline, …) anywhere in the text.
    #[error("it contains control characters")]
    ControlCharacter,
    /// A `..` component: the path would climb out of its root.
    #[error("it must not contain `..`")]
    ParentDir,
    /// An absolute (or Windows-rooted) path where a relative one is expected.
    #[error("it must be relative")]
    NotRelative,
    /// A relative path where an absolute one is expected.
    #[error("it must be absolute")]
    NotAbsolute,
}
