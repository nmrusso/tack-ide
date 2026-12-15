use std::path::{Path, PathBuf};
use std::sync::Arc;

use shared::EventBus;

use crate::application::ports::artifact_change_listener::ArtifactChangeListener;
use crate::domain::events::artifacts_changed::ArtifactsChanged;

/// Turns the watcher's change reports into `ArtifactsChanged` events.
pub(crate) struct ArtifactChangePublisher {
    changes: Arc<dyn EventBus<ArtifactsChanged>>,
}

impl ArtifactChangePublisher {
    pub(crate) fn new(changes: Arc<dyn EventBus<ArtifactsChanged>>) -> Self {
        Self { changes }
    }

    /// The project's workflow setting changed in the app: every working tree of it may show
    /// other artifacts. Published with no paths (nothing changed on disk).
    pub(crate) fn setting_changed(&self, roots: &[PathBuf]) {
        for root in roots {
            self.changes.publish(ArtifactsChanged {
                root: root.clone(),
                paths: Vec::new(),
            });
        }
    }
}

impl ArtifactChangeListener for ArtifactChangePublisher {
    fn changed(&self, root: &Path, mut paths: Vec<String>) {
        paths.sort();
        paths.dedup();
        if paths.is_empty() {
            return;
        }
        self.changes.publish(ArtifactsChanged {
            root: root.to_path_buf(),
            paths,
        });
    }
}
