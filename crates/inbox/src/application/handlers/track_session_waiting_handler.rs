use std::sync::Arc;

use providers::ProviderKind;

use crate::application::commands::track_session_waiting_command::TrackSessionWaitingCommand;
use crate::application::ports::session_providers::SessionProviders;
use crate::application::services::pending_requests::PendingRequests;
use crate::domain::types::request_signal::RequestSignal;

/// A Codex session waiting for the user becomes an `OpenSession` item (Codex has no way to be
/// answered from outside); any session that stops waiting loses it. Claude sessions are
/// answered through their hooks: their waiting adds nothing here.
#[derive(Clone)]
pub struct TrackSessionWaitingHandler {
    requests: PendingRequests,
    sessions: Arc<dyn SessionProviders>,
}

impl TrackSessionWaitingHandler {
    pub(crate) fn new(requests: PendingRequests, sessions: Arc<dyn SessionProviders>) -> Self {
        Self { requests, sessions }
    }

    pub fn handle(&self, command: TrackSessionWaitingCommand) {
        let session_id = command.session_id;
        if !command.waiting {
            self.requests.update(session_id, |session| {
                session.settle(&RequestSignal::StoppedWaiting)
            });
            return;
        }
        if self.sessions.provider_of(session_id) == Some(ProviderKind::Codex) {
            let at = self.requests.now();
            self.requests
                .update(session_id, |session| session.wait_in_terminal(at));
        }
    }
}
