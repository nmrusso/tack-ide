use std::sync::Arc;

use shared::RootAllowList;

use shared::EventBus;

use crate::application::commands::refresh_changes_command::RefreshChangesCommand;
use crate::application::ports::git::Git;
use crate::application::validations::known_directory::known_directory;
use crate::domain::events::changes_updated::ChangesUpdated;
use crate::domain::types::changes_error::ChangesError;
use crate::domain::types::refresh_reason::RefreshReason;

/// Publishes `ChangesUpdated` for the worktree a directory is in (on demand today; the file
/// watcher and the agents' hooks will dispatch it later).
///
/// Blocking (runs git): `Clone` for async entry points.
#[derive(Clone)]
pub struct RefreshChangesHandler {
    git: Arc<dyn Git>,
    updated: Arc<dyn EventBus<ChangesUpdated>>,
    roots: RootAllowList,
}

impl RefreshChangesHandler {
    pub(crate) fn new(
        git: Arc<dyn Git>,
        updated: Arc<dyn EventBus<ChangesUpdated>>,
        roots: RootAllowList,
    ) -> Self {
        Self {
            git,
            updated,
            roots,
        }
    }

    pub fn handle(&self, command: RefreshChangesCommand) -> Result<(), ChangesError> {
        let directory = known_directory(&command.directory, &self.roots)?;
        let location = self.git.locate(&directory)?;
        self.updated.publish(ChangesUpdated {
            root: location.root,
            repository: location.repository,
            reasons: vec![RefreshReason::OnDemand],
        });
        Ok(())
    }
}
