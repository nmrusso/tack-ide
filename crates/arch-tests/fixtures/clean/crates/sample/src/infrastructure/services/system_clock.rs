use crate::domain::services::session_clock::SessionClock;

/// A unit struct that implements a port is a value (injected as `Arc<dyn SessionClock>`).
pub(crate) struct SystemClock;

impl SystemClock {
    pub(crate) fn shared() -> std::sync::Arc<dyn SessionClock> {
        std::sync::Arc::new(Self)
    }
}

impl SessionClock for SystemClock {
    fn now(&self) -> i64 {
        0
    }
}
