use std::sync::Arc;

use crate::application::commands::unwatch_all_artifacts_command::UnwatchAllArtifactsCommand;
use crate::application::ports::artifact_watcher::ArtifactWatcher;

/// Stops following every working tree at once (the app is exiting); returns how many were
/// followed.
#[derive(Clone)]
pub struct UnwatchAllArtifactsHandler {
    watcher: Arc<dyn ArtifactWatcher>,
}

impl UnwatchAllArtifactsHandler {
    pub(crate) fn new(watcher: Arc<dyn ArtifactWatcher>) -> Self {
        Self { watcher }
    }

    pub fn handle(&self, _command: UnwatchAllArtifactsCommand) -> usize {
        let stopped = self.watcher.unwatch_all();
        if stopped > 0 {
            tracing::info!(
                roots = stopped,
                "stopped following every working tree's artifacts"
            );
        }
        stopped
    }
}
