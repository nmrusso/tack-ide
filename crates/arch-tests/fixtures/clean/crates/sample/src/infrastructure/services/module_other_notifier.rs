use other::wiring::OtherHandlers;

use crate::application::ports::notifier::Notifier;

/// A `module_*` adapter: a port of this module on another module's handlers (its entry point
/// into that module).
pub(crate) struct ModuleOtherNotifier {
    other: OtherHandlers,
}

impl Notifier for ModuleOtherNotifier {
    fn notify(&self, _text: &str) {
        let _ = self.other.count;
    }
}
