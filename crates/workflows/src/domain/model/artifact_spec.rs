use crate::domain::model::artifact_glob::ArtifactGlob;
use crate::domain::model::artifact_kind::ArtifactKind;
use crate::domain::model::artifact_location::ArtifactLocation;
use crate::domain::model::artifact_target::ArtifactTarget;
use crate::domain::model::path_variables::PathVariables;
use crate::domain::model::relative_artifact_path::RelativeArtifactPath;
use crate::domain::model::task_syntax::TaskSyntax;
use crate::domain::types::workflow_error::WorkflowError;

/// One artifact the profile declares: its id, label, where it is and how it is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactSpec {
    id: String,
    label: String,
    location: ArtifactLocation,
    kind: ArtifactKind,
}

impl ArtifactSpec {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        location: ArtifactLocation,
        kind: ArtifactKind,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            location,
            kind,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn location(&self) -> &ArtifactLocation {
        &self.location
    }

    pub fn kind(&self) -> &ArtifactKind {
        &self.kind
    }

    pub fn is_task_list(&self) -> bool {
        matches!(self.kind, ArtifactKind::Tasks(_))
    }

    /// How its tasks are marked, if it is a task list.
    pub fn task_syntax(&self) -> Option<&TaskSyntax> {
        match &self.kind {
            ArtifactKind::Tasks(syntax) => Some(syntax),
            ArtifactKind::Doc => None,
        }
    }

    /// The file (or glob) this artifact is for these variables. A variable without a value is
    /// `UnresolvedVariable`; a value that would leave the project is `PathOutsideRoot`.
    pub fn target(&self, variables: &PathVariables) -> Result<ArtifactTarget, WorkflowError> {
        let unresolved = |variable: crate::domain::types::path_variable::PathVariable| {
            WorkflowError::UnresolvedVariable {
                artifact: self.id.clone(),
                variable: variable.name().to_owned(),
            }
        };
        match &self.location {
            ArtifactLocation::Path(template) => {
                let path = template
                    .resolve(variables, str::to_owned)
                    .map_err(unresolved)?;
                Ok(ArtifactTarget::File(RelativeArtifactPath::new(&path)?))
            }
            ArtifactLocation::Glob(template) => {
                let pattern = template
                    .resolve(variables, globset::escape)
                    .map_err(unresolved)?;
                RelativeArtifactPath::new(&pattern)?;
                Ok(ArtifactTarget::Files(ArtifactGlob::new(&pattern)?))
            }
        }
    }
}
