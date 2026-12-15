use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

use crate::output::output_flow::OutputFlow;
use crate::sync::mutex_ext::MutexExt;

/// The flow of every output the app's page reads now, by the id of the channel it arrives on
/// (the page picks the id, so it can name a channel from its first message on). Clones share
/// them.
#[derive(Debug, Clone, Default)]
pub struct OutputFlows {
    flows: Arc<Mutex<HashMap<u32, Weak<OutputFlow>>>>,
}

impl OutputFlows {
    /// The flow of a channel that starts now, kept while the returned one lives. Open it when
    /// the page's request arrives, before anything slow: a page that goes away meanwhile then
    /// closes it too.
    pub fn open(&self, channel_id: u32, limit: usize) -> Arc<OutputFlow> {
        let flow = Arc::new(OutputFlow::new(limit));
        let mut flows = self.flows.lock_unpoisoned();
        flows.retain(|_, flow| flow.strong_count() > 0);
        let replaced = flows.insert(channel_id, Arc::downgrade(&flow));
        drop(flows);
        if let Some(replaced) = replaced.and_then(|flow| flow.upgrade()) {
            replaced.close();
        }
        flow
    }

    /// The page has taken `taken` messages of `channel_id` so far (`OutputFlow::take`). A
    /// channel that ended meanwhile has nothing to count.
    pub fn take(&self, channel_id: u32, taken: u32) {
        let flow = self
            .flows
            .lock_unpoisoned()
            .get(&channel_id)
            .and_then(Weak::upgrade);
        if let Some(flow) = flow {
            flow.take(taken);
        }
    }

    /// The page is gone: nobody will take what is unread. How many it closed.
    pub fn close_all(&self) -> usize {
        let flows = std::mem::take(&mut *self.flows.lock_unpoisoned());
        let open: Vec<Arc<OutputFlow>> = flows.values().filter_map(Weak::upgrade).collect();
        for flow in &open {
            flow.close();
        }
        open.len()
    }
}
