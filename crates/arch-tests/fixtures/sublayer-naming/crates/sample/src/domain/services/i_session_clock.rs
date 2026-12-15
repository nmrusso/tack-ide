// Offender: ports use standard Rust naming, no `I` prefix.
pub trait ISessionClock: Send + Sync {
    fn now(&self) -> i64;
}
