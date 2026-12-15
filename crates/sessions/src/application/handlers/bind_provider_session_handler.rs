use std::sync::Arc;

use crate::application::commands::bind_provider_session_command::BindProviderSessionCommand;
use crate::application::ports::provider_session_discovery::ProviderSessionDiscovery;
use crate::application::services::session_changes::SessionChanges;
use crate::domain::model::provider_session_id::ProviderSessionId;
use crate::domain::types::session_error::SessionError;
use shared::SessionId;

/// How many times a discovered id already bound to another session is skipped before giving up.
const ATTEMPTS: usize = 3;

/// Binds the id a session's CLI chose itself (Codex) once it is discovered (its rollout file,
/// matched by cwd and launch time), and publishes `ProviderSessionBound`. Does nothing for a
/// session that does not need one (Claude, already bound, closed, failed), when none appears in
/// time, or when the session was launched again meanwhile. An id already bound to another
/// session is skipped (two sessions launched together in one folder).
///
/// Blocking (waits for the file, up to the discovery's limit): entry points run it on a
/// blocking thread, which is why it is `Clone`.
#[derive(Clone)]
pub struct BindProviderSessionHandler {
    changes: SessionChanges,
    discovery: Arc<dyn ProviderSessionDiscovery>,
}

impl BindProviderSessionHandler {
    pub(crate) fn new(
        changes: SessionChanges,
        discovery: Arc<dyn ProviderSessionDiscovery>,
    ) -> Self {
        Self { changes, discovery }
    }

    pub fn handle(&self, command: BindProviderSessionCommand) -> Result<(), SessionError> {
        let id = command.session_id;
        let (provider, cwd, launched_at, mut exclude) = {
            let _changing = self.changes.lock();
            let session = self.changes.find(id)?;
            let Some(launched_at) = session
                .launched_at()
                .filter(|_| session.needs_provider_session_id())
            else {
                return Ok(());
            };
            (
                session.provider(),
                session.cwd().to_owned(),
                launched_at,
                self.bound_to_others(id),
            )
        };

        for _ in 0..ATTEMPTS {
            let Some(found) = self
                .discovery
                .wait_for(provider, &cwd, launched_at, &exclude)
            else {
                tracing::info!(session_id = %id, "no CLI session id found; it cannot be resumed later");
                return Ok(());
            };
            let _changing = self.changes.lock();
            if self.bound_to_others(id).contains(&found) {
                exclude.push(found);
                continue;
            }
            let mut session = self.changes.find(id)?;
            if session.launched_at() != Some(launched_at) || !session.needs_provider_session_id() {
                return Ok(());
            }
            if let Some(bound) =
                session.bind_provider_session(ProviderSessionId::existing(found))?
            {
                tracing::info!(session_id = %id, provider_session_id = %bound.provider_session_id.as_str(), "CLI session id bound");
                self.changes.save(session)?;
                self.changes.publish(bound);
            }
            return Ok(());
        }
        Ok(())
    }

    /// The CLI session ids other sessions have. Hold the lock.
    fn bound_to_others(&self, id: SessionId) -> Vec<String> {
        self.changes
            .all()
            .iter()
            .filter(|session| session.id() != id)
            .filter_map(|session| session.provider_session_id())
            .map(|bound| bound.as_str().to_owned())
            .collect()
    }
}
