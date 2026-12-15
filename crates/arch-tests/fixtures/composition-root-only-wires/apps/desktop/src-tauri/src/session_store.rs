//! Breaks the rule: a repository port is a domain type; it belongs in a module.
pub trait SessionRepository: Send + Sync {
    fn count(&self) -> usize;
}
