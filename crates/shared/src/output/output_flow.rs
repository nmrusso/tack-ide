use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, PoisonError};

use crate::sync::mutex_ext::MutexExt;

/// How much of one output its reader has not taken yet, and the wait of whoever produces it.
///
/// The producer asks to send each message (`admit`) and waits while what is unread reaches the
/// limit; the reader says how many it has taken so far (`take`), in batches. What is unread is
/// therefore never more than the limit plus one message, however slow the reader is, and
/// a message larger than the limit still goes, alone.
///
/// The wait always ends: the reader takes something, the process ends (`finish`) or the
/// reader is gone (`close`).
#[derive(Debug)]
pub struct OutputFlow {
    limit: usize,
    state: Mutex<FlowState>,
    changed: Condvar,
}

#[derive(Debug, Default)]
struct FlowState {
    /// The weight of each message sent and not taken yet, oldest first.
    unread: VecDeque<usize>,
    unread_weight: usize,
    /// How many messages the reader has taken, as it counts them (wraps around).
    taken: u32,
    /// What may be unread since the process ended.
    last_limit: Option<usize>,
    closed: bool,
}

impl OutputFlow {
    /// What a message weighs besides its own bytes: queueing one costs about this much wherever
    /// it waits, so many tiny messages are limited too.
    pub const MESSAGE_OVERHEAD: usize = 512;
    /// The reader says what it took once it took this many bytes since it last said so…
    pub const TAKE_EVERY_BYTES: usize = 64 * 1024;
    /// …or this many messages. Both together stay well below any limit, so a producer that
    /// waits always has an answer coming.
    pub const TAKE_EVERY_MESSAGES: u32 = 32;

    /// The smallest limit: twice what a reader may keep to itself.
    const MIN_LIMIT: usize =
        2 * (Self::TAKE_EVERY_BYTES + Self::TAKE_EVERY_MESSAGES as usize * Self::MESSAGE_OVERHEAD);

    /// Nothing unread; a producer waits once `limit` bytes are (at least twice what a reader
    /// may have taken without saying so yet).
    pub fn new(limit: usize) -> Self {
        Self {
            limit: limit.max(Self::MIN_LIMIT),
            state: Mutex::default(),
            changed: Condvar::new(),
        }
    }

    /// Waits until a message of `size` bytes may be sent and counts it as unread. `false`:
    /// nobody reads any more, do not send it.
    ///
    /// Blocks its thread: never call it holding a lock the reader or whoever ends the process
    /// needs, nor on the thread the reader's answers arrive on.
    #[must_use]
    pub fn admit(&self, size: usize) -> bool {
        let mut state = self.state.lock_unpoisoned();
        while !state.closed && state.unread_weight >= state.last_limit.unwrap_or(self.limit) {
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
        state.count(size)
    }

    /// `admit` without waiting, over the limit if need be: for the few messages that are not
    /// the process's output (an answer, its exit).
    #[must_use]
    pub fn admit_now(&self, size: usize) -> bool {
        self.state.lock_unpoisoned().count(size)
    }

    /// The reader has taken `taken` messages since the beginning (wrapping at `u32::MAX`). A
    /// total, not a difference: an answer lost or overtaken by a later one changes nothing.
    pub fn take(&self, taken: u32) {
        let mut state = self.state.lock_unpoisoned();
        let newly = usize::try_from(taken.wrapping_sub(state.taken)).unwrap_or(usize::MAX);
        if newly == 0 || newly > state.unread.len() {
            return;
        }
        let weight: usize = state.unread.drain(..newly).sum();
        state.unread_weight -= weight;
        state.taken = taken;
        drop(state);
        self.changed.notify_all();
    }

    /// The process ended. What it left in its pipe or PTY is little, so a send that waits goes
    /// on, and so does the rest, up to the limit once more (a process that escaped and still
    /// prints there waits again).
    pub fn finish(&self) {
        let mut state = self.state.lock_unpoisoned();
        if state.last_limit.is_none() {
            state.last_limit = Some(state.unread_weight.saturating_add(self.limit));
        }
        drop(state);
        self.changed.notify_all();
    }

    /// Nobody reads any more: whoever waits goes on, and nothing else is sent.
    pub fn close(&self) {
        let mut state = self.state.lock_unpoisoned();
        state.closed = true;
        state.unread.clear();
        state.unread_weight = 0;
        drop(state);
        self.changed.notify_all();
    }
}

impl FlowState {
    fn count(&mut self, size: usize) -> bool {
        if self.closed {
            return false;
        }
        let weight = size.saturating_add(OutputFlow::MESSAGE_OVERHEAD);
        self.unread.push_back(weight);
        self.unread_weight = self.unread_weight.saturating_add(weight);
        true
    }
}
