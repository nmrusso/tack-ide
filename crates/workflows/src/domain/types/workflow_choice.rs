use crate::domain::types::workflow_preset::WorkflowPreset;

/// What a project's user chose for its workflow, stored in the app (not in the repository).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkflowChoice {
    /// A bundled preset, as the app ships it (an app update updates it).
    Preset(WorkflowPreset),
    /// A profile of their own, as TOML (the same format as `.tack/workflow.toml`).
    Custom(String),
    /// No workflow: Artifacts is disabled, even when a convention is detected.
    Off,
}
