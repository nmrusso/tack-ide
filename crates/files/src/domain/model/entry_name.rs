use crate::domain::types::files_error::FilesError;

/// Longest name most Linux filesystems accept, in bytes.
const MAX_NAME_BYTES: usize = 255;

/// The name of a file or folder inside its parent: one path component, never a path. A name
/// cannot climb out of its folder (`..`), point elsewhere (`/`), or be empty.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EntryName(String);

impl EntryName {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The `attempt`-th name for a copy of this entry: `a.txt` → `a copy.txt`, `a copy 2.txt`…
    /// Folders and dot-files keep the whole name as the stem (`src copy`, `.env copy`).
    pub fn copy_name(&self, attempt: u32, is_directory: bool) -> Self {
        let suffix = if attempt <= 1 {
            " copy".to_owned()
        } else {
            format!(" copy {attempt}")
        };
        let split = if is_directory {
            None
        } else {
            self.0.rfind('.').filter(|&dot| dot > 0)
        };
        let name = match split {
            Some(dot) => format!("{}{suffix}{}", &self.0[..dot], &self.0[dot..]),
            None => format!("{}{suffix}", self.0),
        };
        Self(name)
    }
}

impl TryFrom<&str> for EntryName {
    type Error = FilesError;

    fn try_from(name: &str) -> Result<Self, Self::Error> {
        let invalid = |reason: &str| FilesError::InvalidName {
            name: name.to_owned(),
            reason: reason.to_owned(),
        };
        if name.trim().is_empty() {
            return Err(invalid("it is empty"));
        }
        if name == "." || name == ".." {
            return Err(invalid("it refers to a folder, not a new name"));
        }
        if name.contains('/') || name.contains('\0') {
            return Err(invalid("it cannot contain `/` or NUL"));
        }
        if name.len() > MAX_NAME_BYTES {
            return Err(invalid("it is longer than 255 bytes"));
        }
        Ok(Self(name.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(value: &str) -> EntryName {
        EntryName::try_from(value).expect("valid")
    }

    #[test]
    fn accepts_plain_names_including_dot_files_and_spaces() {
        assert_eq!(name("main.rs").as_str(), "main.rs");
        assert_eq!(name(".env").as_str(), ".env");
        assert_eq!(name("my notes.md").as_str(), "my notes.md");
    }

    #[test]
    fn rejects_names_that_escape_or_are_paths() {
        for bad in ["", "  ", ".", "..", "a/b", "../x", "/etc", "a\0b"] {
            assert!(
                matches!(
                    EntryName::try_from(bad),
                    Err(FilesError::InvalidName { .. })
                ),
                "{bad:?} accepted"
            );
        }
    }

    #[test]
    fn rejects_names_longer_than_255_bytes() {
        assert!(EntryName::try_from("a".repeat(256).as_str()).is_err());
        assert!(EntryName::try_from("a".repeat(255).as_str()).is_ok());
    }

    #[test]
    fn copy_names_keep_the_extension_of_files() {
        assert_eq!(name("a.txt").copy_name(1, false).as_str(), "a copy.txt");
        assert_eq!(name("a.txt").copy_name(2, false).as_str(), "a copy 2.txt");
        assert_eq!(
            name("a.tar.gz").copy_name(1, false).as_str(),
            "a.tar copy.gz"
        );
    }

    #[test]
    fn copy_names_of_folders_dot_files_and_extensionless_files_append() {
        assert_eq!(name("src.d").copy_name(1, true).as_str(), "src.d copy");
        assert_eq!(name(".env").copy_name(1, false).as_str(), ".env copy");
        assert_eq!(
            name("Makefile").copy_name(3, false).as_str(),
            "Makefile copy 3"
        );
    }
}
