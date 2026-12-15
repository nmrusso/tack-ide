use std::collections::HashMap;
use std::sync::Arc;

use crate::application::mappers::task_list_view::TaskListView;
use crate::application::mappers::task_lists_view::TaskListsView;
use crate::application::ports::artifact_files::ArtifactFiles;
use crate::application::queries::read_task_lists_query::ReadTaskListsQuery;
use crate::application::services::artifact_scan::{ArtifactScan, TaskListRead};
use crate::application::services::workflow_resolver::{ResolveRequest, WorkflowResolver};
use crate::domain::model::artifact_target::ArtifactTarget;
use crate::domain::model::path_variables::PathVariables;
use crate::domain::model::relative_artifact_path::RelativeArtifactPath;
use crate::domain::model::task_syntax::TaskSyntax;
use crate::domain::model::workflow_profile::WorkflowProfile;
use crate::domain::types::workflow_error::WorkflowError;

/// Several task lists of one place: the workflow (and its ticket, which may ask git) is worked
/// out once and one budget covers all of them. A file that is not its artifact's, or that cannot
/// be read, is left out (and logged) rather than failing the others.
///
/// Blocking (filesystem, git): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct ReadTaskListsHandler {
    resolver: Arc<WorkflowResolver>,
    files: Arc<dyn ArtifactFiles>,
}

impl ReadTaskListsHandler {
    pub(crate) fn new(resolver: Arc<WorkflowResolver>, files: Arc<dyn ArtifactFiles>) -> Self {
        Self { resolver, files }
    }

    pub fn handle(&self, query: ReadTaskListsQuery) -> Result<TaskListsView, WorkflowError> {
        let resolved = self.resolver.resolve(
            &query.root,
            ResolveRequest {
                branch: query.branch,
                session_name: query.session_name,
                feature: query.feature,
                ticket: query.ticket,
            },
        )?;
        let profile = resolved.profile()?;
        let mut scan = ArtifactScan::new(self.files.as_ref(), &resolved.root);
        // Each artifact is resolved once, however many of its files are asked for.
        let mut artifacts = HashMap::new();
        let mut lists = Vec::new();
        for file in &query.files {
            if !scan.budget().keep_file(&file.path) {
                break;
            }
            let artifact = artifacts
                .entry(file.artifact_id.as_str())
                .or_insert_with_key(|id| task_artifact(profile, &resolved.variables, id));
            let (target, syntax) = match artifact {
                Ok(artifact) => artifact,
                Err(error) => {
                    scan.failed(&file.path, error);
                    continue;
                }
            };
            let path = match RelativeArtifactPath::new(&file.path)
                .and_then(|path| target.select(&file.artifact_id, Some(path)))
            {
                Ok(path) => path,
                Err(error) => {
                    scan.failed(&file.path, &error);
                    continue;
                }
            };
            match scan.task_list(&resolved.root, &path, syntax) {
                TaskListRead::Read(list) => {
                    let kept = scan.budget().keep_tasks(list.tasks());
                    lists.push(TaskListView::new(
                        &file.artifact_id,
                        path.as_str(),
                        Some(&list),
                        kept,
                    ));
                }
                TaskListRead::Missing => {
                    lists.push(TaskListView::new(&file.artifact_id, path.as_str(), None, 0));
                }
                TaskListRead::Failed => {}
                TaskListRead::LeftOut => break,
            }
        }
        Ok(TaskListsView {
            lists,
            is_cut: scan.finish(),
        })
    }
}

/// Where the `tasks` artifact `id` is and how its tasks are marked.
fn task_artifact<'a>(
    profile: &'a WorkflowProfile,
    variables: &PathVariables,
    id: &str,
) -> Result<(ArtifactTarget, &'a TaskSyntax), WorkflowError> {
    let artifact = profile
        .artifact(id)
        .ok_or_else(|| WorkflowError::UnknownArtifact(id.to_owned()))?;
    let syntax = artifact
        .task_syntax()
        .ok_or_else(|| WorkflowError::NotATaskList(id.to_owned()))?;
    Ok((artifact.target(variables)?, syntax))
}
