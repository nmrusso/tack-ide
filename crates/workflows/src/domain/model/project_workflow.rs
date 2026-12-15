use crate::domain::model::workflow_profile::WorkflowProfile;
use crate::domain::types::workflow_choice::WorkflowChoice;
use crate::domain::types::workflow_error::WorkflowError;
use crate::domain::types::workflow_preset::WorkflowPreset;

/// The workflow a project's user set in the app (stored per project, never in the repository):
/// a preset, a profile of their own, or Off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectWorkflow {
    project_id: String,
    choice: WorkflowChoice,
}

impl ProjectWorkflow {
    pub fn preset(project_id: impl Into<String>, preset: WorkflowPreset) -> Self {
        Self {
            project_id: project_id.into(),
            choice: WorkflowChoice::Preset(preset),
        }
    }

    /// A profile of the user's own: it must be a valid profile.
    pub fn custom(
        project_id: impl Into<String>,
        text: impl Into<String>,
    ) -> Result<Self, WorkflowError> {
        let text = text.into();
        WorkflowProfile::parse(&text)?;
        Ok(Self {
            project_id: project_id.into(),
            choice: WorkflowChoice::Custom(text),
        })
    }

    pub fn off(project_id: impl Into<String>) -> Self {
        Self {
            project_id: project_id.into(),
            choice: WorkflowChoice::Off,
        }
    }

    /// As stored, without checking a custom profile again (it may have been written by an older
    /// app: it is checked when used).
    pub fn restored(project_id: impl Into<String>, choice: WorkflowChoice) -> Self {
        Self {
            project_id: project_id.into(),
            choice,
        }
    }

    pub fn project_id(&self) -> &str {
        &self.project_id
    }

    pub fn choice(&self) -> &WorkflowChoice {
        &self.choice
    }

    pub fn is_off(&self) -> bool {
        self.choice == WorkflowChoice::Off
    }

    /// The preset it uses, if it is one.
    pub fn preset_used(&self) -> Option<WorkflowPreset> {
        match self.choice {
            WorkflowChoice::Preset(preset) => Some(preset),
            _ => None,
        }
    }

    /// The profile's TOML text; `None` when Off.
    pub fn profile_text(&self) -> Option<&str> {
        match &self.choice {
            WorkflowChoice::Preset(preset) => Some(preset.profile_text()),
            WorkflowChoice::Custom(text) => Some(text),
            WorkflowChoice::Off => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preset_uses_its_bundled_profile() {
        let workflow = ProjectWorkflow::preset("p1", WorkflowPreset::Kiro);
        assert_eq!(workflow.preset_used(), Some(WorkflowPreset::Kiro));
        assert_eq!(
            workflow.profile_text(),
            Some(WorkflowPreset::Kiro.profile_text())
        );
        assert!(!workflow.is_off());
    }

    #[test]
    fn a_custom_profile_must_be_valid() {
        assert!(matches!(
            ProjectWorkflow::custom("p1", "version = 1\n"),
            Err(WorkflowError::InvalidProfile(_))
        ));
        let text = "version = 1\n[workflow]\nname = \"Mine\"\n";
        let workflow = ProjectWorkflow::custom("p1", text).expect("valid");
        assert_eq!(workflow.profile_text(), Some(text));
        assert_eq!(workflow.preset_used(), None);
    }

    #[test]
    fn off_has_no_profile() {
        let workflow = ProjectWorkflow::off("p1");
        assert!(workflow.is_off());
        assert_eq!(workflow.profile_text(), None);
    }
}
