use shared::RelativePath;

use crate::domain::types::workflow_error::WorkflowError;

/// A file or folder inside the project, relative to its root, `/`-separated and normalized:
/// never the root itself, never absolute, never climbing out with `..` (the kernel's
/// `RelativePath` rule).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RelativeArtifactPath(RelativePath);

impl RelativeArtifactPath {
    /// Reads a path relative to the project's root.
    ///
    /// # Errors
    ///
    /// `PathOutsideRoot` when `path` is the root itself, absolute, or climbs out with `..`.
    pub fn new(path: &str) -> Result<Self, WorkflowError> {
        match RelativePath::parse(path) {
            Ok(relative) if !relative.is_root() => Ok(Self(relative)),
            _ => Err(WorkflowError::PathOutsideRoot(path.to_owned())),
        }
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// The top-level entry the path lives in (`.CHANGELOG` for `.CHANGELOG/X/PLAN.md`).
    pub fn first_component(&self) -> &str {
        self.0.components().next().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(raw: &str) -> Result<String, WorkflowError> {
        RelativeArtifactPath::new(raw).map(|path| path.as_str().to_owned())
    }

    #[test]
    fn normalizes_dots_and_repeated_separators() {
        assert_eq!(path("./a//b/./c.md").ok().as_deref(), Some("a/b/c.md"));
        // A `:` names a drive or a file's stream on Windows: refused there.
        let colon = (!cfg!(windows)).then_some("docs/a:b.md");
        assert_eq!(path("docs/a:b.md").ok().as_deref(), colon);
    }

    #[test]
    fn rejects_absolute_empty_and_climbing_paths() {
        for raw in [
            "",
            "/etc/passwd",
            "a/../../b",
            "..",
            "a/..",
            "./",
            "C:\\x",
            "\\x",
            "a\nb",
        ] {
            assert!(
                matches!(path(raw), Err(WorkflowError::PathOutsideRoot(ref given)) if given == raw),
                "{raw:?} accepted"
            );
        }
    }

    #[test]
    fn its_first_component_is_the_top_level_entry() {
        let path = RelativeArtifactPath::new(".CHANGELOG/T-1/PLAN.md").expect("valid");
        assert_eq!(path.first_component(), ".CHANGELOG");
        let file = RelativeArtifactPath::new("PLAN.md").expect("valid");
        assert_eq!(file.first_component(), "PLAN.md");
    }
}
