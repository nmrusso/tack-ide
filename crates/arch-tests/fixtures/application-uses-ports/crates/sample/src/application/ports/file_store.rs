// Allowed: the port the handler should use instead.
pub trait FileStore: Send + Sync {
    fn read(&self, path: &str) -> Option<String>;
}
