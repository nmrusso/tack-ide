use globset::{GlobBuilder, GlobMatcher};

use crate::domain::types::workflow_error::WorkflowError;

/// A resolved glob of a `glob` artifact (`.CHANGELOG/ABC-1/*.md`). `*` and `?` stay within one
/// folder; `**` crosses folders.
#[derive(Debug, Clone)]
pub struct ArtifactGlob {
    pattern: String,
    matcher: GlobMatcher,
}

impl ArtifactGlob {
    pub fn new(pattern: &str) -> Result<Self, WorkflowError> {
        let matcher = GlobBuilder::new(pattern)
            .literal_separator(true)
            .build()
            .map_err(|error| {
                WorkflowError::InvalidProfile(format!("artifact glob `{pattern}`: {error}"))
            })?
            .compile_matcher();
        Ok(Self {
            pattern: pattern.to_owned(),
            matcher,
        })
    }

    pub fn as_str(&self) -> &str {
        &self.pattern
    }

    pub fn is_match(&self, path: &str) -> bool {
        self.matcher.is_match(path)
    }

    /// The leading folders without any glob character: where to look for matches.
    pub fn base_dir(&self) -> String {
        self.components().0.join("/")
    }

    /// How many folders below `base_dir` a match can be; `None` with `**`.
    pub fn depth_below_base(&self) -> Option<usize> {
        let (_, below) = self.components();
        if below.contains(&"**") {
            None
        } else {
            Some(below.len())
        }
    }

    /// The components before the first one with a glob character, and the rest.
    fn components(&self) -> (Vec<&str>, Vec<&str>) {
        let components: Vec<&str> = self
            .pattern
            .split('/')
            .filter(|component| !component.is_empty() && *component != ".")
            .collect();
        let first_glob = components
            .iter()
            .position(|component| component.contains(['*', '?', '[', '{']))
            .unwrap_or_else(|| components.len().saturating_sub(1));
        let (base, below) = components.split_at(first_glob);
        (base.to_vec(), below.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_stays_within_a_folder() {
        let glob = ArtifactGlob::new(".CHANGELOG/A-1/*.md").expect("valid");
        assert!(glob.is_match(".CHANGELOG/A-1/notes.md"));
        assert!(!glob.is_match(".CHANGELOG/A-1/sub/notes.md"));
        assert!(!glob.is_match(".CHANGELOG/A-1/notes.txt"));
    }

    #[test]
    fn double_star_crosses_folders() {
        let glob = ArtifactGlob::new("docs/**/*.md").expect("valid");
        assert!(glob.is_match("docs/a/b/c.md"));
        assert_eq!(glob.depth_below_base(), None);
    }

    #[test]
    fn its_base_is_the_folders_before_the_first_glob_character() {
        let glob = ArtifactGlob::new(".CHANGELOG/A-1/*.md").expect("valid");
        assert_eq!(glob.base_dir(), ".CHANGELOG/A-1");
        assert_eq!(glob.depth_below_base(), Some(1));
        let root = ArtifactGlob::new("*.md").expect("valid");
        assert_eq!(root.base_dir(), "");
        assert_eq!(root.depth_below_base(), Some(1));
        let nested = ArtifactGlob::new("a/*/b/*.md").expect("valid");
        assert_eq!(nested.base_dir(), "a");
        assert_eq!(nested.depth_below_base(), Some(3));
    }

    #[test]
    fn rejects_a_malformed_glob() {
        assert!(matches!(
            ArtifactGlob::new("docs/[a.md"),
            Err(WorkflowError::InvalidProfile(_))
        ));
    }
}
