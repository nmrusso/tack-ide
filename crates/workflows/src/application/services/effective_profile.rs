use std::path::{Path, PathBuf};
use std::sync::Arc;

use shared::RootAllowList;

use crate::application::ports::artifact_files::ArtifactFiles;
use crate::application::ports::workflow_profile_source::WorkflowProfileSource;
use crate::application::ports::workflow_projects::WorkflowProjects;
use crate::application::services::repo_profile::RepoProfile;
use crate::application::validations::known_root::known_root;
use crate::domain::model::workflow_profile::WorkflowProfile;
use crate::domain::repositories::project_workflow_repository::ProjectWorkflowRepository;
use crate::domain::services::workflow_detector;
use crate::domain::types::workflow_error::WorkflowError;
use crate::domain::types::workflow_preset::WorkflowPreset;
use crate::domain::types::workflow_source::WorkflowSource;

/// The profile in effect for a working tree and where it comes from. `P` is the profile parsed
/// (the default) or, before it is checked, its TOML text (`EffectiveWorkflow<String>`).
pub(crate) struct EffectiveWorkflow<P = WorkflowProfile> {
    pub(crate) source: WorkflowSource,
    /// The preset in use (set in the app or detected).
    pub(crate) preset: Option<WorkflowPreset>,
    pub(crate) profile: Option<P>,
}

impl EffectiveWorkflow<String> {
    /// The same workflow with its profile checked; an invalid profile fails.
    pub(crate) fn parse(self) -> Result<EffectiveWorkflow, WorkflowError> {
        Ok(EffectiveWorkflow {
            source: self.source,
            preset: self.preset,
            profile: self
                .profile
                .as_deref()
                .map(WorkflowProfile::parse)
                .transpose()?,
        })
    }
}

/// Works out the profile in effect for a working tree: the repository's file > the project's
/// setting in the app (Off: none) > the detected convention > none. Also where requests point
/// (a known root, an open project's root) and the repository's own profile file.
pub(crate) struct EffectiveProfile {
    source: Arc<dyn WorkflowProfileSource>,
    files: Arc<dyn ArtifactFiles>,
    store: Arc<dyn ProjectWorkflowRepository>,
    projects: Arc<dyn WorkflowProjects>,
    roots: RootAllowList,
}

impl EffectiveProfile {
    pub(crate) fn new(
        source: Arc<dyn WorkflowProfileSource>,
        files: Arc<dyn ArtifactFiles>,
        store: Arc<dyn ProjectWorkflowRepository>,
        projects: Arc<dyn WorkflowProjects>,
        roots: RootAllowList,
    ) -> Self {
        Self {
            source,
            files,
            store,
            projects,
            roots,
        }
    }

    /// The root a request is about; it must be known (`RootAllowList`).
    pub(crate) fn root(&self, raw: &str) -> Result<PathBuf, WorkflowError> {
        known_root(raw, &self.roots)
    }

    /// The root folder of an open project.
    pub(crate) fn project_root(&self, project_id: &str) -> Result<PathBuf, WorkflowError> {
        self.projects
            .root_of(project_id)
            .ok_or_else(|| WorkflowError::UnknownProject(project_id.to_owned()))
    }

    /// The profile in effect at the working tree `root` (the project it belongs to, if any,
    /// decides the app's setting); an unreadable or invalid profile fails.
    pub(crate) fn at(&self, root: &Path) -> Result<EffectiveWorkflow, WorkflowError> {
        let project = self.projects.project_of(root);
        self.text(root, project.as_deref())?.parse()
    }

    /// The profile in effect at `root` for the project `project_id`, as text (not checked yet).
    pub(crate) fn text_of_project(
        &self,
        root: &Path,
        project_id: &str,
    ) -> Result<EffectiveWorkflow<String>, WorkflowError> {
        self.text(root, Some(project_id))
    }

    fn text(
        &self,
        root: &Path,
        project: Option<&str>,
    ) -> Result<EffectiveWorkflow<String>, WorkflowError> {
        if let Some(repo) = RepoProfile::read(self.source.as_ref(), root)? {
            return Ok(EffectiveWorkflow {
                source: WorkflowSource::Repo,
                preset: None,
                profile: Some(repo.text),
            });
        }
        if let Some(workflow) = project.map(|id| self.store.find(id)).transpose()?.flatten() {
            let source = if workflow.is_off() {
                WorkflowSource::Off
            } else {
                WorkflowSource::App
            };
            return Ok(EffectiveWorkflow {
                source,
                preset: workflow.preset_used(),
                profile: workflow.profile_text().map(str::to_owned),
            });
        }
        Ok(match self.detect(root) {
            Some(preset) => EffectiveWorkflow {
                source: WorkflowSource::Detected,
                preset: Some(preset),
                profile: Some(preset.profile_text().to_owned()),
            },
            None => EffectiveWorkflow {
                source: WorkflowSource::None,
                preset: None,
                profile: None,
            },
        })
    }

    /// Whether the repository at `root` has its own profile file (valid or not).
    pub(crate) fn has_repo_profile(&self, root: &Path) -> Result<bool, WorkflowError> {
        Ok(RepoProfile::read(self.source.as_ref(), root)?.is_some())
    }

    /// Absolute path of the repository's profile file in effect at `root` (or where a new one
    /// goes).
    pub(crate) fn repo_file(&self, root: &Path) -> Result<PathBuf, WorkflowError> {
        RepoProfile::path(self.source.as_ref(), root)
    }

    /// Writes a profile to the repository at `root`; never overwrites one.
    pub(crate) fn create_repo_profile(&self, root: &Path, text: &str) -> Result<(), WorkflowError> {
        RepoProfile::create(self.source.as_ref(), root, text)
    }

    /// The convention the files at `root` follow; only the paths the conventions need are
    /// looked at (never every feature or ticket folder). A folder that cannot be read counts as
    /// empty (logged).
    pub(crate) fn detect(&self, root: &Path) -> Option<WorkflowPreset> {
        workflow_detector::detect(|dir, names| {
            self.files
                .any_folder_holds(root, dir, names)
                .inspect_err(|error| {
                    tracing::warn!(error = %shared::error_chain(error), dir, root = %root.display(), "cannot look for a workflow convention");
                })
                .unwrap_or(false)
        })
    }
}
