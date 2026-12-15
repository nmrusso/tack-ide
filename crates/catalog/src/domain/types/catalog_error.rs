use std::error::Error as StdError;
use std::io;
use std::path::Path;

use thiserror::Error;

/// Everything that can go wrong in the Catalog module.
///
/// A failure caused by the filesystem keeps that failure as its `source()`; its message
/// describes only itself (the command reports the whole chain).
#[derive(Debug, Error)]
pub enum CatalogError {
    /// The request itself is wrong (a relative path).
    #[error("{0}")]
    InvalidInput(String),
    /// The root is no open project's folder nor a live session's.
    #[error("`{0}` is not an open project's folder nor a session's")]
    UnknownRoot(String),
    /// Reading a file no listing returned (only listed definitions can be read).
    #[error("`{0}` is not a listed skill, command, agent or prompt")]
    NotListed(String),
    #[error("`{0}` does not exist")]
    NotFound(String),
    #[error("`{path}` is too large to show ({bytes} bytes)")]
    TooLarge { path: String, bytes: u64 },
    #[error("cannot read `{path}`")]
    Io {
        path: String,
        #[source]
        source: Box<dyn StdError + Send + Sync>,
    },
    #[error("cannot watch `{path}`")]
    Watch {
        path: String,
        #[source]
        source: io::Error,
    },
}

impl CatalogError {
    /// Reading `path` failed with `source` (an I/O error, or the Files module's error).
    pub fn io(path: &Path, source: impl StdError + Send + Sync + 'static) -> Self {
        Self::Io {
            path: path.display().to_string(),
            source: Box::new(source),
        }
    }
}
