//! Allowed: a `module_*` adapter is the entry point into the other module.
use other::wiring::OtherHandlers;

use crate::application::ports::notifier::Notifier;

pub(crate) struct ModuleOtherNotifier {
    other: OtherHandlers,
}

impl Notifier for ModuleOtherNotifier {
    fn notify(&self, _text: &str) {
        let _ = self.other.count;
    }
}
