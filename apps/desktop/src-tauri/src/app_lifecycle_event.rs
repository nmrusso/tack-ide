use shared::Timestamp;

/// What happened to the app process itself, published on the app's `EventBus`.
///
/// Lives in the composition root because no module owns the process. If a module ever needs to
/// react to it (e.g. terminals killing their PTYs on exit), it moves to `shared` as a contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppLifecycleEvent {
    Started { at: Timestamp },
    Exiting { at: Timestamp },
}
