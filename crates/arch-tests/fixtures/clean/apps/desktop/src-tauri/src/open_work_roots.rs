//! The root may hold a module's handlers and ask them (it is an entry point).
use sample::wiring::Handlers;

pub struct OpenWorkRoots {
    handlers: Handlers,
}

impl OpenWorkRoots {
    pub fn new(handlers: Handlers) -> Self {
        Self { handlers }
    }
}
