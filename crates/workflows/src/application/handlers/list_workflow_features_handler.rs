use std::sync::Arc;

use crate::application::mappers::workflow_feature_view::WorkflowFeatureView;
use crate::application::mappers::workflow_features_view::WorkflowFeaturesView;
use crate::application::queries::list_workflow_features_query::ListWorkflowFeaturesQuery;
use crate::application::services::effective_profile::EffectiveProfile;
use crate::application::services::feature_resolver::FeatureResolver;
use crate::application::services::working_trees::WorkingTrees;
use crate::application::validations::optional_text::optional_text;
use crate::domain::types::workflow_error::WorkflowError;

/// The feature folders of the profile in effect at a working tree, most recently changed first,
/// and the one in use. None (no picker) when the profile has no `{feature}` or there is no
/// profile.
///
/// Blocking (filesystem, git): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct ListWorkflowFeaturesHandler {
    effective: Arc<EffectiveProfile>,
    features: Arc<FeatureResolver>,
    trees: Arc<WorkingTrees>,
}

impl ListWorkflowFeaturesHandler {
    pub(crate) fn new(
        effective: Arc<EffectiveProfile>,
        features: Arc<FeatureResolver>,
        trees: Arc<WorkingTrees>,
    ) -> Self {
        Self {
            effective,
            features,
            trees,
        }
    }

    pub fn handle(
        &self,
        query: ListWorkflowFeaturesQuery,
    ) -> Result<WorkflowFeaturesView, WorkflowError> {
        let picked = optional_text(query.feature);
        // Only the profile and the branch: no ticket to work out (that may ask git).
        let root = self.effective.root(&query.root)?;
        let effective = self.effective.at(&root)?;
        let branch = optional_text(query.branch).or_else(|| self.trees.branch(&root));
        let none = WorkflowFeaturesView {
            dir: None,
            features: Vec::new(),
            current: None,
            branch_feature: None,
        };
        let Some(profile) = effective.profile.as_ref() else {
            return Ok(none);
        };
        let Some(rule) = profile.feature_rule() else {
            return Ok(none);
        };
        let Some(choice) =
            self.features
                .choose(&root, profile, branch.as_deref(), picked.as_deref())
        else {
            return Ok(none);
        };
        let mut folders = choice.folders;
        folders.sort_by(|a, b| {
            b.modified_ms
                .cmp(&a.modified_ms)
                .then_with(|| b.name.cmp(&a.name))
        });
        Ok(WorkflowFeaturesView {
            dir: Some(rule.dir().to_owned()),
            features: folders.iter().map(WorkflowFeatureView::from).collect(),
            current: choice.current,
            branch_feature: choice.of_branch,
        })
    }
}
