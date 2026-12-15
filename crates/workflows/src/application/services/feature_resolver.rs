use std::path::Path;
use std::sync::Arc;

use crate::application::ports::artifact_files::ArtifactFiles;
use crate::domain::model::feature_rule::FeatureRule;
use crate::domain::model::workflow_profile::WorkflowProfile;
use crate::domain::types::feature_folder::FeatureFolder;

/// The feature folders of a profile in a working tree and the one in use.
pub(crate) struct FeatureChoice {
    pub(crate) folders: Vec<FeatureFolder>,
    pub(crate) current: Option<String>,
    /// The folder named like the branch, if there is one.
    pub(crate) of_branch: Option<String>,
}

/// Works out the feature folder a working tree is on, for profiles with a `[feature]`.
pub(crate) struct FeatureResolver {
    files: Arc<dyn ArtifactFiles>,
}

impl FeatureResolver {
    pub(crate) fn new(files: Arc<dyn ArtifactFiles>) -> Self {
        Self { files }
    }

    /// The feature folders of `profile` at `root` and the one in use (`picked` when it exists);
    /// `None` when the profile has no `[feature]`. A folder that cannot be listed has none
    /// (logged).
    pub(crate) fn choose(
        &self,
        root: &Path,
        profile: &WorkflowProfile,
        branch: Option<&str>,
        picked: Option<&str>,
    ) -> Option<FeatureChoice> {
        let rule = profile.feature_rule()?;
        let folders = self
            .files
            .list_folders(root, rule.dir())
            .inspect_err(|error| {
                tracing::warn!(error = %shared::error_chain(error), dir = rule.dir(), "cannot list the feature folders");
            })
            .unwrap_or_default();
        Some(FeatureChoice {
            current: rule.pick(&folders, branch, picked),
            of_branch: FeatureRule::branch_folder(&folders, branch),
            folders,
        })
    }
}
