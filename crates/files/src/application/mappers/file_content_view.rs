use serde::Serialize;

use crate::application::mappers::file_version_view::FileVersionView;
use crate::domain::model::file_contents::FileContents;

/// A file opened for the editor, by `kind`: its text, or why it is not shown (binary, too large).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FileContentView {
    Text {
        content: String,
        version: FileVersionView,
    },
    Image {
        data: String,
    },
    Binary {
        /// Bytes.
        #[specta(type = specta_typescript::Number)]
        size: u64,
    },
    TooLarge {
        /// Bytes.
        #[specta(type = specta_typescript::Number)]
        size: u64,
        /// The largest file the editor opens, in bytes.
        #[specta(type = specta_typescript::Number)]
        limit: u64,
    },
}

impl From<FileContents> for FileContentView {
    fn from(contents: FileContents) -> Self {
        match contents {
            FileContents::Text { content, version } => Self::Text {
                content,
                version: (&version).into(),
            },
            FileContents::Binary { size } => Self::Binary { size },
            FileContents::TooLarge { size, limit } => Self::TooLarge { size, limit },
        }
    }
}
