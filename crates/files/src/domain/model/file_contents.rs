use crate::domain::model::file_version::FileVersion;
use crate::domain::types::file_limits::{BINARY_SNIFF_BYTES, MAX_TEXT_FILE_BYTES};

/// What opening a file gives the editor: its text and version, or why it is not shown as text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileContents {
    Text {
        content: String,
        version: FileVersion,
    },
    Binary {
        size: u64,
    },
    TooLarge {
        size: u64,
        limit: u64,
    },
}

impl FileContents {
    /// A file of `size` bytes is not read at all: it is too large for the editor.
    pub fn exceeds_text_limit(size: u64) -> bool {
        size > MAX_TEXT_FILE_BYTES
    }

    pub fn too_large(size: u64) -> Self {
        Self::TooLarge {
            size,
            limit: MAX_TEXT_FILE_BYTES,
        }
    }

    /// Text when the bytes are UTF-8 with no NUL in the first KiBs; binary otherwise.
    pub fn classify(bytes: Vec<u8>, modified_ms: u64) -> Self {
        let size = bytes.len() as u64;
        let sniffed = &bytes[..bytes.len().min(BINARY_SNIFF_BYTES)];
        if sniffed.contains(&0) {
            return Self::Binary { size };
        }
        let version = FileVersion::of(&bytes, modified_ms);
        match String::from_utf8(bytes) {
            Ok(content) => Self::Text { content, version },
            Err(_) => Self::Binary { size },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_text_is_text_with_its_version() {
        let contents = FileContents::classify("héllo\n".as_bytes().to_vec(), 7);
        let FileContents::Text { content, version } = contents else {
            panic!("not text: {contents:?}");
        };
        assert_eq!(content, "héllo\n");
        assert_eq!(version, FileVersion::of("héllo\n".as_bytes(), 7));
    }

    #[test]
    fn nul_bytes_or_invalid_utf8_are_binary() {
        assert_eq!(
            FileContents::classify(vec![b'a', 0, b'b'], 1),
            FileContents::Binary { size: 3 }
        );
        assert_eq!(
            FileContents::classify(vec![0xff, 0xfe, 0x41], 1),
            FileContents::Binary { size: 3 }
        );
    }

    #[test]
    fn files_over_the_limit_are_too_large() {
        assert!(!FileContents::exceeds_text_limit(MAX_TEXT_FILE_BYTES));
        assert!(FileContents::exceeds_text_limit(MAX_TEXT_FILE_BYTES + 1));
        assert_eq!(
            FileContents::too_large(MAX_TEXT_FILE_BYTES + 1),
            FileContents::TooLarge {
                size: MAX_TEXT_FILE_BYTES + 1,
                limit: MAX_TEXT_FILE_BYTES
            }
        );
    }

    #[test]
    fn an_empty_file_is_text() {
        assert!(matches!(
            FileContents::classify(Vec::new(), 1),
            FileContents::Text { .. }
        ));
    }
}
