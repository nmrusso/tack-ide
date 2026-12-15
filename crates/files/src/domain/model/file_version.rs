use std::hash::{DefaultHasher, Hasher};

/// The version of a file's content as it was read: a hash of the bytes plus the modification
/// time. Two versions are the same content when their hashes match; the time is informative
/// (a `touch` does not make a file "changed").
///
/// The hash is only compared within one run of the app (the UI keeps it while a file is open),
/// so the std hasher is enough.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileVersion {
    hash: String,
    modified_ms: u64,
}

impl FileVersion {
    pub fn of(bytes: &[u8], modified_ms: u64) -> Self {
        let mut hasher = DefaultHasher::new();
        hasher.write(bytes);
        hasher.write_usize(bytes.len());
        Self {
            hash: format!("{:016x}", hasher.finish()),
            modified_ms,
        }
    }

    pub fn hash(&self) -> &str {
        &self.hash
    }

    pub fn modified_ms(&self) -> u64 {
        self.modified_ms
    }

    /// The content this version describes is the one whose hash is `expected`.
    pub fn has_content_hash(&self, expected: &str) -> bool {
        self.hash == expected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_bytes_give_the_same_hash_whatever_the_time() {
        let a = FileVersion::of(b"hello", 1);
        let b = FileVersion::of(b"hello", 2);
        assert!(a.has_content_hash(b.hash()));
        assert_eq!(a.hash().len(), 16);
    }

    #[test]
    fn different_bytes_give_different_hashes() {
        let a = FileVersion::of(b"hello", 1);
        let b = FileVersion::of(b"hello!", 1);
        assert!(!a.has_content_hash(b.hash()));
    }
}
