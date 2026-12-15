use std::path::Path;
use std::sync::Arc;

use crate::application::mappers::artifact_file_view::ArtifactFileView;
use crate::application::mappers::artifact_kind_view::ArtifactKindView;
use crate::application::mappers::artifact_listing_view::ArtifactListingView;
use crate::application::mappers::artifact_view::ArtifactView;
use crate::application::mappers::task_progress_view::TaskProgressView;
use crate::application::ports::artifact_files::ArtifactFiles;
use crate::application::services::artifact_scan::{ArtifactScan, TaskListRead};
use crate::domain::model::artifact_spec::ArtifactSpec;
use crate::domain::model::artifact_target::ArtifactTarget;
use crate::domain::model::path_variables::PathVariables;
use crate::domain::model::relative_artifact_path::RelativeArtifactPath;
use crate::domain::model::workflow_profile::WorkflowProfile;
use crate::domain::types::workflow_error::WorkflowError;

/// A profile's artifacts in a working tree: each one's files and, for task lists, their
/// progress. A file that cannot be read is listed without progress (and logged) rather than
/// failing the whole list. Shared by the panel, the sessions' badge and the settings preview.
pub(crate) struct ArtifactLister {
    files: Arc<dyn ArtifactFiles>,
}

impl ArtifactLister {
    pub(crate) fn new(files: Arc<dyn ArtifactFiles>) -> Self {
        Self { files }
    }

    pub(crate) fn list(
        &self,
        root: &Path,
        profile: &WorkflowProfile,
        variables: &PathVariables,
    ) -> ArtifactListingView {
        let mut scan = ArtifactScan::new(self.files.as_ref(), root);
        let claimed = profile.claimed_paths(variables);
        let mut artifacts = Vec::with_capacity(profile.artifacts().len());
        for artifact in profile.artifacts() {
            let mut view = ArtifactView {
                id: artifact.id().to_owned(),
                label: artifact.label().to_owned(),
                kind: ArtifactKindView::from(artifact.kind()),
                files: Vec::new(),
                missing_variable: None,
            };
            match artifact.target(variables) {
                // Always listed, whatever room is left: there are as many as artifacts at most.
                Ok(ArtifactTarget::File(path)) => {
                    view.files.push(file_view(&mut scan, root, artifact, &path));
                }
                Ok(ArtifactTarget::Files(glob)) => {
                    for path in scan.matches(&glob, &claimed) {
                        view.files.push(file_view(&mut scan, root, artifact, &path));
                    }
                }
                Err(WorkflowError::UnresolvedVariable { variable, .. }) => {
                    view.missing_variable = Some(variable);
                }
                Err(error) => scan.failed(artifact.id(), &error),
            }
            artifacts.push(view);
        }
        ArtifactListingView {
            artifacts,
            is_cut: scan.finish(),
        }
    }

    /// The progress of the first task list that can be read, in the order `list` gives them;
    /// nothing after it is looked at.
    pub(crate) fn first_progress(
        &self,
        root: &Path,
        profile: &WorkflowProfile,
        variables: &PathVariables,
    ) -> Option<TaskProgressView> {
        let mut scan = ArtifactScan::new(self.files.as_ref(), root);
        let progress = first_progress(&mut scan, root, profile, variables);
        scan.finish();
        progress
    }
}

fn first_progress(
    scan: &mut ArtifactScan<'_>,
    root: &Path,
    profile: &WorkflowProfile,
    variables: &PathVariables,
) -> Option<TaskProgressView> {
    let claimed = profile.claimed_paths(variables);
    for artifact in profile.artifacts() {
        let Some(syntax) = artifact.task_syntax() else {
            continue;
        };
        let paths = match artifact.target(variables) {
            Ok(ArtifactTarget::File(path)) => vec![path],
            Ok(ArtifactTarget::Files(glob)) => scan.matches(&glob, &claimed),
            Err(WorkflowError::UnresolvedVariable { .. }) => continue,
            Err(error) => {
                scan.failed(artifact.id(), &error);
                continue;
            }
        };
        for path in paths {
            match scan.task_list(root, &path, syntax) {
                TaskListRead::Read(list) => return Some(TaskProgressView::from(&list)),
                TaskListRead::LeftOut => return None,
                TaskListRead::Missing | TaskListRead::Failed => {}
            }
        }
    }
    None
}

fn file_view(
    scan: &mut ArtifactScan<'_>,
    root: &Path,
    artifact: &ArtifactSpec,
    path: &RelativeArtifactPath,
) -> ArtifactFileView {
    let (exists, progress) = match artifact.task_syntax() {
        Some(syntax) => match scan.task_list(root, path, syntax) {
            TaskListRead::Read(list) => (true, Some(TaskProgressView::from(&list))),
            TaskListRead::Missing => (false, None),
            TaskListRead::Failed => (true, None),
            TaskListRead::LeftOut => (scan.exists(path), None),
        },
        None => (scan.exists(path), None),
    };
    ArtifactFileView {
        path: path.as_str().to_owned(),
        exists,
        progress,
    }
}
