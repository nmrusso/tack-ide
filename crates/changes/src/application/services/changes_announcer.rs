use std::sync::Arc;

use shared::EventBus;

use crate::application::ports::git_state_listener::GitStateListener;
use crate::domain::events::changes_updated::ChangesUpdated;
use crate::domain::types::git_location::GitLocation;
use crate::domain::types::refresh_reason::RefreshReason;

/// Announces that a followed worktree's changes may be different (`ChangesUpdated`), saying
/// why, in the log too.
#[derive(Clone)]
pub(crate) struct ChangesAnnouncer {
    updated: Arc<dyn EventBus<ChangesUpdated>>,
}

impl ChangesAnnouncer {
    pub(crate) fn new(updated: Arc<dyn EventBus<ChangesUpdated>>) -> Self {
        Self { updated }
    }
}

impl GitStateListener for ChangesAnnouncer {
    fn git_state_changed(&self, location: &GitLocation, reasons: &[RefreshReason]) {
        let why: Vec<String> = reasons.iter().map(ToString::to_string).collect();
        tracing::info!(
            root = %location.root.display(),
            reasons = %why.join(", "),
            "changes refresh triggered"
        );
        self.updated.publish(ChangesUpdated {
            root: location.root.clone(),
            repository: location.repository.clone(),
            reasons: reasons.to_vec(),
        });
    }
}
