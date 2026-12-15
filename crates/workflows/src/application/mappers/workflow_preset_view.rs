use serde::{Deserialize, Serialize};

use crate::domain::types::workflow_preset::WorkflowPreset;

/// A bundled preset: `sdd` (`.CHANGELOG/<TICKET>/`), `specKit` (`specs/<feature>/`) or `kiro`
/// (`.kiro/specs/<feature>/`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum WorkflowPresetView {
    Sdd,
    SpecKit,
    Kiro,
}

impl From<WorkflowPreset> for WorkflowPresetView {
    fn from(preset: WorkflowPreset) -> Self {
        match preset {
            WorkflowPreset::Sdd => Self::Sdd,
            WorkflowPreset::SpecKit => Self::SpecKit,
            WorkflowPreset::Kiro => Self::Kiro,
        }
    }
}

impl From<WorkflowPresetView> for WorkflowPreset {
    fn from(preset: WorkflowPresetView) -> Self {
        match preset {
            WorkflowPresetView::Sdd => Self::Sdd,
            WorkflowPresetView::SpecKit => Self::SpecKit,
            WorkflowPresetView::Kiro => Self::Kiro,
        }
    }
}
