use serde::Serialize;

use crate::domain::types::file_content::FileContent;

/// One side of a file diff (the file at a revision).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RevisionContentView {
    /// The file does not exist on this side (added or deleted).
    Missing,
    Text {
        text: String,
    },
    /// Not shown; `size` in bytes (saturates at 4 GiB).
    Binary {
        size: u32,
    },
    /// Over the viewer's limit, not read; `size` in bytes (saturates at 4 GiB).
    TooLarge {
        size: u32,
    },
}

impl From<FileContent> for RevisionContentView {
    fn from(content: FileContent) -> Self {
        match content {
            FileContent::Missing => Self::Missing,
            FileContent::Text(text) => Self::Text { text },
            FileContent::Binary { size } => Self::Binary {
                size: saturated(size),
            },
            FileContent::TooLarge { size } => Self::TooLarge {
                size: saturated(size),
            },
        }
    }
}

/// Bytes as a plain JS number (`u64` would need a `bigint`).
fn saturated(size: u64) -> u32 {
    u32::try_from(size).unwrap_or(u32::MAX)
}
