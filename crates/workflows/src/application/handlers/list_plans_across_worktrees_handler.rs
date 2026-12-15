use std::sync::Arc;

use crate::application::mappers::plan_view::PlanView;
use crate::application::mappers::plans_index_view::PlansIndexView;
use crate::application::mappers::task_progress_view::TaskProgressView;
use crate::application::ports::artifact_files::ArtifactFiles;
use crate::application::queries::list_plans_across_worktrees_query::ListPlansAcrossWorktreesQuery;
use crate::application::services::artifact_scan::{ArtifactScan, TaskListRead};
use crate::application::services::effective_profile::EffectiveProfile;
use crate::application::services::working_trees::WorkingTrees;
use crate::domain::model::any_value_matcher::AnyValueMatcher;
use crate::domain::model::artifact_spec::ArtifactSpec;
use crate::domain::model::relative_artifact_path::RelativeArtifactPath;
use crate::domain::model::workflow_profile::WorkflowProfile;
use crate::domain::model::worktree::Worktree;
use crate::domain::services::plan_index::PlanIndex;
use crate::domain::types::plan_candidate::PlanCandidate;
use crate::domain::types::workflow_error::WorkflowError;

/// The plans index: every plan (`tasks` artifact, for any ticket) in the repository and its
/// worktrees, each shown once with its progress. The profile of the given root is used for
/// every working tree. All of them share one budget (`artifact_limits`).
///
/// Blocking (filesystem, git): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct ListPlansAcrossWorktreesHandler {
    effective: Arc<EffectiveProfile>,
    trees: Arc<WorkingTrees>,
    files: Arc<dyn ArtifactFiles>,
}

impl ListPlansAcrossWorktreesHandler {
    pub(crate) fn new(
        effective: Arc<EffectiveProfile>,
        trees: Arc<WorkingTrees>,
        files: Arc<dyn ArtifactFiles>,
    ) -> Self {
        Self {
            effective,
            trees,
            files,
        }
    }

    pub fn handle(
        &self,
        query: ListPlansAcrossWorktreesQuery,
    ) -> Result<PlansIndexView, WorkflowError> {
        let root = self.effective.root(&query.root)?;
        let profile = self
            .effective
            .at(&root)?
            .profile
            .ok_or(WorkflowError::NoProfile)?;
        let worktrees = self.trees.list(&root);

        let mut scan = ArtifactScan::new(self.files.as_ref(), &root);
        let mut index = PlanIndex::default();
        for artifact in profile.artifacts().iter().filter(|a| a.is_task_list()) {
            let Some(matcher) = artifact.location().any_value_matcher() else {
                continue;
            };
            for (tree, worktree) in worktrees.iter().enumerate() {
                let copies = copies_of(&mut scan, &profile, artifact, &matcher, tree, worktree);
                for copy in copies {
                    index.add(copy, |plan| scan.budget().keep_file(&plan.path));
                }
            }
        }

        let mut plans = Vec::new();
        for plan in index.into_plans() {
            let worktree = &worktrees[plan.worktree];
            let Some(artifact) = profile.artifact(&plan.artifact_id) else {
                continue;
            };
            let (Some(syntax), Ok(path)) = (
                artifact.task_syntax(),
                RelativeArtifactPath::new(&plan.path),
            ) else {
                continue;
            };
            let list = match scan.task_list(&worktree.path, &path, syntax) {
                TaskListRead::Read(list) => list,
                TaskListRead::Missing | TaskListRead::Failed => continue,
                TaskListRead::LeftOut => break,
            };
            plans.push(PlanView {
                artifact_id: plan.artifact_id,
                label: artifact.label().to_owned(),
                path: plan.path,
                worktree_path: worktree.path.display().to_string(),
                branch: worktree.branch.clone(),
                is_main_worktree: worktree.is_main,
                owned: plan.owned,
                ticket: plan.ticket,
                progress: TaskProgressView::from(&list),
            });
        }
        Ok(PlansIndexView {
            plans,
            is_cut: scan.finish(),
        })
    }
}

/// The copies of `artifact` found in one working tree (`tree` is its place in the list).
fn copies_of(
    scan: &mut ArtifactScan<'_>,
    profile: &WorkflowProfile,
    artifact: &ArtifactSpec,
    matcher: &AnyValueMatcher,
    tree: usize,
    worktree: &Worktree,
) -> Vec<PlanCandidate> {
    let (dir, depth) = artifact.location().search_area();
    let files = scan.list(&worktree.path, &dir, depth, &|path| matcher.is_match(path));
    if files.is_empty() {
        return Vec::new();
    }
    let variables = profile.variables(worktree.branch.as_deref(), None, worktree.feature_name());
    let own = artifact.target(&variables).ok();
    files
        .into_iter()
        .filter_map(|path| {
            let captured = matcher.capture(&path)?;
            let owned = own.as_ref().is_some_and(|own| own.covers(&path));
            Some(PlanCandidate {
                artifact_id: artifact.id().to_owned(),
                ticket: captured.ticket.or(captured.feature).or(captured.branch),
                path,
                worktree: tree,
                is_main: worktree.is_main,
                owned,
            })
        })
        .collect()
}
