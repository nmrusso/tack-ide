/// A file's content at one side of a diff (a commit, or the working tree).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileContent {
    /// The file does not exist there (added after, or deleted before).
    Missing,
    /// Readable text (invalid UTF-8 replaced).
    Text(String),
    /// Binary content: not shown.
    Binary { size: u64 },
    /// Over the size the viewer opens: not read.
    TooLarge { size: u64 },
}

impl FileContent {
    /// Files over this size are not read for the diff viewer.
    pub const MAX_TEXT_BYTES: u64 = 2 * 1024 * 1024;

    /// What `bytes` are: binary if a NUL appears in the first 8000 bytes (git's own heuristic).
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        if size > Self::MAX_TEXT_BYTES {
            Self::TooLarge { size }
        } else if bytes.iter().take(8000).any(|byte| *byte == 0) {
            Self::Binary { size }
        } else {
            Self::Text(String::from_utf8_lossy(bytes).into_owned())
        }
    }

    pub fn is_missing(&self) -> bool {
        matches!(self, Self::Missing)
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_binary_and_too_large() {
        assert_eq!(
            FileContent::from_bytes(b"hi\n"),
            FileContent::Text("hi\n".to_owned())
        );
        assert_eq!(
            FileContent::from_bytes(b"a\0b"),
            FileContent::Binary { size: 3 }
        );
        let big = vec![b'a'; usize::try_from(FileContent::MAX_TEXT_BYTES).expect("fits") + 1];
        assert!(matches!(
            FileContent::from_bytes(&big),
            FileContent::TooLarge { .. }
        ));
        assert!(FileContent::Missing.is_missing());
        assert_eq!(FileContent::Text("x".to_owned()).text(), Some("x"));
    }
}
