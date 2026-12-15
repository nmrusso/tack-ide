use std::sync::Arc;

use crate::application::commands::unwatch_artifacts_command::UnwatchArtifactsCommand;
use crate::application::ports::artifact_watcher::ArtifactWatcher;
use crate::application::validations::absolute_root::absolute_root;
use crate::domain::types::workflow_error::WorkflowError;

/// Stops following a working tree's artifacts.
#[derive(Clone)]
pub struct UnwatchArtifactsHandler {
    watcher: Arc<dyn ArtifactWatcher>,
}

impl UnwatchArtifactsHandler {
    pub(crate) fn new(watcher: Arc<dyn ArtifactWatcher>) -> Self {
        Self { watcher }
    }

    pub fn handle(&self, command: UnwatchArtifactsCommand) -> Result<(), WorkflowError> {
        let root = absolute_root(&command.root)?;
        self.watcher.unwatch(&root);
        Ok(())
    }
}
