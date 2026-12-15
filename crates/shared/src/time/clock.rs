use crate::time::timestamp::Timestamp;

/// Port: where "now" comes from. Inject `Arc<dyn Clock>`; never read the system time directly.
pub trait Clock: Send + Sync {
    fn now(&self) -> Timestamp;
}
