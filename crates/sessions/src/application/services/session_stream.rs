use std::sync::{Arc, Mutex};

use shared::{MutexExt, OutputTail};

use crate::application::ports::session_output::SessionOutput;

/// The output of one session's terminal: the page's output it goes to now, and its last bytes,
/// so a page that was reloaded takes it up where the one before left it.
pub(crate) struct SessionStream {
    state: Mutex<StreamState>,
}

struct StreamState {
    recent: OutputTail,
    /// `None` once the page that read it is gone; the CLI runs on meanwhile.
    view: Option<Arc<dyn SessionOutput>>,
    ended: bool,
}

impl SessionStream {
    /// How much recent output a session keeps for the next page: several full screens of a
    /// terminal interface, which then redraws itself.
    const RECENT: usize = 256 * 1024;

    pub(crate) fn new(view: Arc<dyn SessionOutput>) -> Self {
        Self {
            state: Mutex::new(StreamState {
                recent: OutputTail::new(Self::RECENT),
                view: Some(view),
                ended: false,
            }),
        }
    }

    /// Goes to `view` from now on, its recent output first. A chunk that waits for the view
    /// before is among the recent output: that view is released, and nothing is lost.
    pub(crate) fn attach(&self, view: Arc<dyn SessionOutput>) {
        let previous = {
            let mut state = self.state.lock_unpoisoned();
            if !state.recent.is_empty() {
                // Under the lock, so what is printed meanwhile comes after; the first chunk of
                // an output never waits.
                view.send(state.recent.contiguous().to_vec());
            }
            if state.ended {
                view.process_ended();
            }
            state.view.replace(view)
        };
        if let Some(previous) = previous {
            previous.release();
        }
    }

    /// Lets go of the page it goes to; whether it had one.
    pub(crate) fn detach(&self) -> bool {
        let view = self.state.lock_unpoisoned().view.take();
        view.is_some_and(|view| {
            view.release();
            true
        })
    }
}

impl SessionOutput for SessionStream {
    fn send(&self, chunk: Vec<u8>) {
        let view = {
            let mut state = self.state.lock_unpoisoned();
            state.recent.push(&chunk);
            state.view.clone()
        };
        // Outside the lock: it may wait, and a reload must be able to let go of the view.
        if let Some(view) = view {
            view.send(chunk);
        }
    }

    fn process_ended(&self) {
        let view = {
            let mut state = self.state.lock_unpoisoned();
            state.ended = true;
            state.view.clone()
        };
        if let Some(view) = view {
            view.process_ended();
        }
    }
}
