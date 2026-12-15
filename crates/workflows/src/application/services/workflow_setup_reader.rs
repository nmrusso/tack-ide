use std::sync::Arc;

use crate::application::mappers::workflow_preset_option_view::WorkflowPresetOptionView;
use crate::application::mappers::workflow_profile_form_view::WorkflowProfileFormView;
use crate::application::mappers::workflow_setup_view::WorkflowSetupView;
use crate::application::services::effective_profile::EffectiveProfile;
use crate::domain::model::workflow_profile::WorkflowProfile;
use crate::domain::types::workflow_error::WorkflowError;
use crate::domain::types::workflow_preset::WorkflowPreset;

/// A project's workflow setup as the settings page shows it. An invalid profile in effect is
/// reported (`problem`), not failed on, so the page can still offer to fix it.
pub(crate) struct WorkflowSetupReader {
    effective: Arc<EffectiveProfile>,
}

impl WorkflowSetupReader {
    pub(crate) fn new(effective: Arc<EffectiveProfile>) -> Self {
        Self { effective }
    }

    pub(crate) fn read(&self, project_id: &str) -> Result<WorkflowSetupView, WorkflowError> {
        let root = self.effective.project_root(project_id)?;
        let effective = self.effective.text_of_project(&root, project_id)?;
        let (profile, problem) = match effective
            .profile
            .as_deref()
            .map(WorkflowProfile::parse_with_document)
        {
            Some(Ok((_, document))) => (Some(WorkflowProfileFormView::from(&document)), None),
            Some(Err(error)) => (None, Some(shared::error_chain(&error))),
            None => (None, None),
        };
        Ok(WorkflowSetupView {
            project_id: project_id.to_owned(),
            source: effective.source.into(),
            preset: effective.preset.map(Into::into),
            profile,
            detected: self.effective.detect(&root).map(Into::into),
            repo_file: self.effective.repo_file(&root)?.display().to_string(),
            problem,
            presets: presets(),
        })
    }
}

/// Every bundled preset with its profile.
fn presets() -> Vec<WorkflowPresetOptionView> {
    WorkflowPreset::ALL
        .into_iter()
        .filter_map(|preset| {
            let (profile, document) =
                WorkflowProfile::parse_with_document(preset.profile_text()).ok()?;
            Some(WorkflowPresetOptionView {
                preset: preset.into(),
                name: profile.name().to_owned(),
                profile: WorkflowProfileFormView::from(&document),
            })
        })
        .collect()
}
