//! Breaks the rule: an adapter on another module that is not a `module_*` one.
use other::wiring;

use crate::application::ports::notifier::Notifier;

pub(crate) struct OtherNotifier {
    other: wiring::OtherHandlers,
}

impl Notifier for OtherNotifier {
    fn notify(&self, _text: &str) {
        let _ = self.other.count;
    }
}
