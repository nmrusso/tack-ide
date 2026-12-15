use crate::domain::types::detected_kind::DetectedKind;

/// A run configuration found in a worktree's files, before it is a `RunConfiguration`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedRun {
    pub kind: DetectedKind,
    /// What identifies it in the project (`package:dev`, `cargo:app/server`…).
    pub key: String,
    pub name: String,
    pub command: String,
    /// Relative to the worktree (`""` = its root).
    pub cwd: String,
    /// The port variable and its default, when the tool is known to read one.
    pub port: Option<(String, u16)>,
}
