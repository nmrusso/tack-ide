use std::collections::HashMap;
use std::io::{self, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::sync::Mutex;
use std::time::Duration;

use shared::MutexExt;

use crate::domain::types::hook_request_id::HookRequestId;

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
    waiting: Mutex<HashMap<HookRequestId, UnixStream>>,
}

impl HookReplyRegistry {
    /// How long writing a reply may take (the hook reads it at once).
    const WRITE_BUDGET: Duration = Duration::from_secs(1);

    /// Keeps `stream` until `request` is answered or closed. Refused (and the stream is not kept)
    /// when that id already waits, whatever session each one named, or `max` hooks do.
    pub(crate) fn register(
        &self,
        request: HookRequestId,
        stream: UnixStream,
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

    pub(crate) fn take(&self, request: &HookRequestId) -> Option<UnixStream> {
        self.waiting.lock_unpoisoned().remove(request)
    }

    /// Ends every waiting connection without a reply (the hooks fall back to the CLI's prompt).
    pub(crate) fn close_all(&self) {
        let waiting: Vec<UnixStream> = self
            .waiting
            .lock_unpoisoned()
            .drain()
            .map(|(_, stream)| stream)
            .collect();
        for stream in waiting {
            stream.shutdown(Shutdown::Both).ok();
        }
    }

    /// Writes one frame (`u32` big-endian length + `body`) and closes the connection.
    pub(crate) fn reply(mut stream: UnixStream, body: &[u8]) -> io::Result<()> {
        let length = u32::try_from(body.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "reply too long"))?;
        stream.set_write_timeout(Some(Self::WRITE_BUDGET))?;
        let written = stream
            .write_all(&length.to_be_bytes())
            .and_then(|()| stream.write_all(body))
            .and_then(|()| stream.flush());
        stream.shutdown(Shutdown::Both).ok();
        written
    }
}
