use std::sync::Arc;

use crate::application::commands::watch_artifacts_command::WatchArtifactsCommand;
use crate::application::ports::artifact_change_listener::ArtifactChangeListener;
use crate::application::ports::artifact_watcher::ArtifactWatcher;
use crate::application::services::effective_profile::EffectiveProfile;
use crate::application::services::workflow_resolver::{ResolveRequest, WorkflowResolver};
use crate::domain::model::watch_scope::WatchScope;
use crate::domain::services::workflow_detector;
use crate::domain::types::workflow_error::WorkflowError;

/// Follows a working tree's artifacts; changes are published as `ArtifactsChanged`. Without a
/// usable profile the profile's folder and the folders of the conventions the app detects are
/// followed, so creating or fixing either is noticed.
///
/// Blocking (filesystem, git): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct WatchArtifactsHandler {
    effective: Arc<EffectiveProfile>,
    resolver: Arc<WorkflowResolver>,
    watcher: Arc<dyn ArtifactWatcher>,
    listener: Arc<dyn ArtifactChangeListener>,
}

impl WatchArtifactsHandler {
    pub(crate) fn new(
        effective: Arc<EffectiveProfile>,
        resolver: Arc<WorkflowResolver>,
        watcher: Arc<dyn ArtifactWatcher>,
        listener: Arc<dyn ArtifactChangeListener>,
    ) -> Self {
        Self {
            effective,
            resolver,
            watcher,
            listener,
        }
    }

    pub fn handle(&self, command: WatchArtifactsCommand) -> Result<(), WorkflowError> {
        let unconfigured = || WatchScope::unconfigured(workflow_detector::search_dirs());
        let resolved = self.resolver.resolve(
            &command.root,
            ResolveRequest {
                branch: command.branch,
                session_name: command.session_name,
                feature: command.feature,
                ticket: command.ticket,
            },
        );
        let (root, scope) = match resolved {
            Ok(resolved) => {
                let scope = resolved
                    .profile
                    .as_ref()
                    .map_or_else(unconfigured, |profile| {
                        profile.watch_scope(&resolved.variables)
                    });
                (resolved.root, scope)
            }
            Err(WorkflowError::InvalidProfile(_) | WorkflowError::UnsupportedVersion { .. }) => {
                (self.effective.root(&command.root)?, unconfigured())
            }
            Err(error) => return Err(error),
        };
        self.watcher.watch(&root, scope, self.listener.clone())
    }
}
