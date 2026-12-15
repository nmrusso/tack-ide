use serde::Serialize;

use crate::domain::model::workflow_profile::WorkflowProfile;

/// A workflow profile as the UI sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowProfileView {
    pub name: String,
    pub version: u32,
}

impl From<&WorkflowProfile> for WorkflowProfileView {
    fn from(profile: &WorkflowProfile) -> Self {
        Self {
            name: profile.name().to_owned(),
            version: profile.version(),
        }
    }
}
