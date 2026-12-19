use std::collections::HashMap;
use std::io;
use std::sync::Mutex;

use shared::MutexExt;

use crate::domain::types::hook_request_id::HookRequestId;
use crate::infrastructure::services::hook_connection::HookConnection;

/// Why a hook is not kept waiting (it falls back to the CLI's prompt).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(crate) enum NotRegistered {
    #[error("a hook with that request id already waits")]
    AlreadyWaiting,
    #[error("too many hooks wait already")]
    TooMany,
}

/// The connections of the hooks waiting for the app's decision, by request id. Whoever takes a
/// connection first owns its end: the reply (`HookDecisions`), the hook going away (the
/// listener's watch), or the listener stopping.
#[derive(Default)]
pub(crate) struct HookReplyRegistry {
    /// Every update is a single call, so the map stays consistent even after a panic.
    waiting: Mutex<HashMap<HookRequestId, HookConnection>>,
}

impl HookReplyRegistry {
    /// Keeps `stream` until `request` is answered or closed. Refused (and the stream is not kept)
    /// when that id already waits, whatever session each one named, or `max` hooks do.
    pub(crate) fn register(
        &self,
        request: HookRequestId,
        stream: HookConnection,
        max: usize,
    ) -> Result<(), NotRegistered> {
        let mut waiting = self.waiting.lock_unpoisoned();
        if waiting.contains_key(&request) {
            return Err(NotRegistered::AlreadyWaiting);
        }
        if waiting.len() >= max {
            return Err(NotRegistered::TooMany);
        }
        waiting.insert(request, stream);
        Ok(())
    }

    pub(crate) fn take(&self, request: &HookRequestId) -> Option<HookConnection> {
        self.waiting.lock_unpoisoned().remove(request)
    }

    /// Ends every waiting connection without a decision (the hooks fall back to the CLI's prompt).
    pub(crate) fn close_all(&self) {
        let waiting: Vec<(HookRequestId, HookConnection)> =
            self.waiting.lock_unpoisoned().drain().collect();
        for (request, stream) in waiting {
            stream.release(&request);
        }
    }

    /// Writes one frame (`u32` big-endian length + `body`) and closes the connection.
    pub(crate) fn reply(stream: HookConnection, body: &[u8]) -> io::Result<()> {
        stream.reply(body)
    }
}
