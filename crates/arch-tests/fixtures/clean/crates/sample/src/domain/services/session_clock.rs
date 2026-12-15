/// A port the domain knows: re-exporting it is contract.
pub trait SessionClock: Send + Sync {
    fn now(&self) -> i64;
}
