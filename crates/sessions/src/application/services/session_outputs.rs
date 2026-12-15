use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

use shared::{MutexExt, SessionId};

use crate::application::ports::session_output::SessionOutput;
use crate::application::services::session_stream::SessionStream;

/// The output of each session launched so far that is still in use (its terminal still holds
/// it), so a reloaded UI can release them all, their channels lead nowhere now, and then attach
/// to each again.
#[derive(Clone, Default)]
pub(crate) struct SessionOutputs {
    live: Arc<Mutex<HashMap<SessionId, Weak<SessionStream>>>>,
}

impl SessionOutputs {
    /// What session `id`'s new terminal writes to: `view`, until another one is attached.
    pub(crate) fn track(
        &self,
        id: SessionId,
        view: Arc<dyn SessionOutput>,
    ) -> Arc<dyn SessionOutput> {
        let stream = Arc::new(SessionStream::new(view));
        let mut live = self.live.lock_unpoisoned();
        live.retain(|_, stream| stream.strong_count() > 0);
        live.insert(id, Arc::downgrade(&stream));
        stream
    }

    /// Sends session `id`'s output to `view` from now on, its recent output first; whether its
    /// terminal still writes any.
    pub(crate) fn attach(&self, id: SessionId, view: Arc<dyn SessionOutput>) -> bool {
        let stream = self.live.lock_unpoisoned().get(&id).and_then(Weak::upgrade);
        stream.is_some_and(|stream| {
            stream.attach(view);
            true
        })
    }

    /// Releases every output still in use; how many it released. Their sessions can be attached
    /// again.
    pub(crate) fn release_all(&self) -> usize {
        let streams: Vec<Arc<SessionStream>> = self
            .live
            .lock_unpoisoned()
            .values()
            .filter_map(Weak::upgrade)
            .collect();
        streams.iter().filter(|stream| stream.detach()).count()
    }
}
