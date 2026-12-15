use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use shared::{MutexExt, SessionId};

use crate::application::ports::transcript_watch::TranscriptWatch;
use crate::domain::model::agent_id::AgentId;

/// The open watches, by the subagent they follow.
type Watches = HashMap<(SessionId, AgentId), Box<dyn TranscriptWatch>>;

/// The transcript watches the UI has open, one per subagent.
#[derive(Clone, Default)]
pub(crate) struct TranscriptWatches {
    watches: Arc<Mutex<Watches>>,
}

impl TranscriptWatches {
    /// Keeps `watch` for the subagent; one it had before is stopped.
    pub(crate) fn replace(
        &self,
        session_id: SessionId,
        agent_id: AgentId,
        watch: Box<dyn TranscriptWatch>,
    ) {
        let previous = self
            .watches
            .lock_unpoisoned()
            .insert((session_id, agent_id), watch);
        if let Some(previous) = previous {
            previous.stop();
        }
    }

    /// Stops the watches on the subagents of `session_id`.
    pub(crate) fn stop_session(&self, session_id: SessionId) {
        let mut watches = self.watches.lock_unpoisoned();
        let keys: Vec<(SessionId, AgentId)> = watches
            .keys()
            .filter(|(session, _)| *session == session_id)
            .cloned()
            .collect();
        for key in keys {
            if let Some(watch) = watches.remove(&key) {
                watch.stop();
            }
        }
    }

    /// Stops every watch; returns how many there were.
    pub(crate) fn stop_all(&self) -> usize {
        let stopped: Vec<Box<dyn TranscriptWatch>> = self
            .watches
            .lock_unpoisoned()
            .drain()
            .map(|(_, watch)| watch)
            .collect();
        for watch in &stopped {
            watch.stop();
        }
        stopped.len()
    }

    /// Stops the subagent's watch; `false` if it had none.
    pub(crate) fn stop(&self, session_id: SessionId, agent_id: AgentId) -> bool {
        let removed = self
            .watches
            .lock_unpoisoned()
            .remove(&(session_id, agent_id));
        removed.map(|watch| watch.stop()).is_some()
    }
}
