use crate::domain::model::artifact_glob::ArtifactGlob;
use crate::domain::model::relative_artifact_path::RelativeArtifactPath;
use crate::domain::types::workflow_error::WorkflowError;

/// What an artifact points to once its variables are resolved: one file or a glob of files.
#[derive(Debug, Clone)]
pub enum ArtifactTarget {
    File(RelativeArtifactPath),
    Files(ArtifactGlob),
}

impl ArtifactTarget {
    /// Whether `path` (root-relative, `/`-separated) is one of the artifact's files: its own
    /// file, or a match of its glob.
    pub fn covers(&self, path: &str) -> bool {
        match self {
            Self::File(own) => own.as_str() == path,
            Self::Files(glob) => glob.is_match(path),
        }
    }

    /// The file a request for artifact `artifact` reads: a `path` artifact its own file (asking
    /// for it by name is fine); a glob artifact the requested one, which it must cover. Anything
    /// else is `InvalidInput`.
    pub fn select(
        &self,
        artifact: &str,
        requested: Option<RelativeArtifactPath>,
    ) -> Result<RelativeArtifactPath, WorkflowError> {
        match (self, requested) {
            (Self::File(own), None) => Ok(own.clone()),
            (target, Some(requested)) if target.covers(requested.as_str()) => Ok(requested),
            (_, Some(requested)) => Err(WorkflowError::InvalidInput(format!(
                "`{}` is not a file of artifact `{artifact}`",
                requested.as_str()
            ))),
            (Self::Files(_), None) => Err(WorkflowError::InvalidInput(format!(
                "artifact `{artifact}` is a glob: say which of its files to read"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(raw: &str) -> RelativeArtifactPath {
        RelativeArtifactPath::new(raw).expect("valid")
    }

    fn file(raw: &str) -> ArtifactTarget {
        ArtifactTarget::File(path(raw))
    }

    fn files(pattern: &str) -> ArtifactTarget {
        ArtifactTarget::Files(ArtifactGlob::new(pattern).expect("valid"))
    }

    fn refusal(result: Result<RelativeArtifactPath, WorkflowError>) -> String {
        match result {
            Err(WorkflowError::InvalidInput(message)) => message,
            other => panic!("expected InvalidInput, got {other:?}"),
        }
    }

    #[test]
    fn a_file_covers_only_itself() {
        let plan = file(".CHANGELOG/A-1/PLAN.md");
        assert!(plan.covers(".CHANGELOG/A-1/PLAN.md"));
        assert!(!plan.covers(".CHANGELOG/A-1/tests.md"));
        assert!(!plan.covers(".CHANGELOG/A-2/PLAN.md"));
    }

    #[test]
    fn a_glob_covers_its_matches() {
        let notes = files(".CHANGELOG/A-1/*.md");
        assert!(notes.covers(".CHANGELOG/A-1/notes.md"));
        assert!(!notes.covers(".CHANGELOG/A-1/sub/notes.md"));
        assert!(!notes.covers("docs/notes.md"));
    }

    #[test]
    fn a_file_is_selected_without_asking_or_by_its_own_name() {
        let own = ".CHANGELOG/A-1/PLAN.md";
        let selected = file(own).select("plan", None).expect("selected");
        assert_eq!(selected.as_str(), own);
        let named = file(own).select("plan", Some(path(own))).expect("named");
        assert_eq!(named.as_str(), own);
    }

    #[test]
    fn a_glob_selects_the_requested_file_it_covers() {
        let selected = files(".CHANGELOG/A-1/*.md")
            .select("notes", Some(path(".CHANGELOG/A-1/notes.md")))
            .expect("selected");
        assert_eq!(selected.as_str(), ".CHANGELOG/A-1/notes.md");
    }

    #[test]
    fn a_file_the_artifact_does_not_cover_is_refused() {
        assert_eq!(
            refusal(file("PLAN.md").select("plan", Some(path("other.md")))),
            "`other.md` is not a file of artifact `plan`"
        );
        assert_eq!(
            refusal(files("docs/*.md").select("notes", Some(path("src/a.md")))),
            "`src/a.md` is not a file of artifact `notes`"
        );
    }

    #[test]
    fn a_glob_needs_to_be_told_which_file() {
        assert_eq!(
            refusal(files("docs/*.md").select("notes", None)),
            "artifact `notes` is a glob: say which of its files to read"
        );
    }
}
