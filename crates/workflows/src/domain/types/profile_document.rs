use serde::{Deserialize, Serialize};

/// The workflow profile as written in TOML, before its rules are checked
/// (`WorkflowProfile::from_document` turns it into the domain model). Unknown keys are rejected
/// so a typo is an error, not a silently ignored setting. Also what the app writes when it
/// stores or exports a profile edited in the settings form.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProfileDocument {
    /// Checked before the rules (`WorkflowProfile::document_of`); read on its own when the rest
    /// is not a document, so a newer profile is reported as such.
    pub(crate) version: toml::Value,
    pub(crate) workflow: WorkflowSection,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) ticket: Option<TicketSection>,
    /// Since version 2: where the feature folders are and how one is picked (`{feature}`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) feature: Option<FeatureSection>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) artifacts: Vec<ArtifactSection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WorkflowSection {
    pub(crate) name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TicketSection {
    pub(crate) from_branch: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FeatureSection {
    /// The folder holding one folder per feature (`specs`).
    pub(crate) dir: String,
    /// `branch` (default) or `latest` (`FeatureSource`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) from: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ArtifactSection {
    pub(crate) id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) glob: Option<String>,
    pub(crate) kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) tasks: Option<TasksSection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TasksSection {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) pending: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) in_progress: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) done: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) blocked: Option<String>,
    /// Only checkboxes under this heading count (e.g. `"Tasks"`); the whole file when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) section: Option<String>,
}
