use std::io;

/// What can go wrong measuring resources.
///
/// A failure caused by reading the system keeps that I/O error as its `source()`; its message
/// describes only itself (the command reports the whole chain).
#[derive(Debug, thiserror::Error)]
pub enum ResourceError {
    /// The system's process table answered nonsense.
    #[error("process information is unavailable: {0}")]
    Unavailable(String),
    /// A file of the system's process table cannot be read (no `/proc`).
    #[error("process information is unavailable: cannot read `{path}`")]
    Unreadable {
        path: String,
        #[source]
        source: io::Error,
    },
    /// A request the module refuses (e.g. an interval out of range).
    #[error("{field}: {reason}")]
    InvalidInput { field: String, reason: String },
}
