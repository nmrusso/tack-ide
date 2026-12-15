pub trait Notifier: Send + Sync {
    fn notify(&self, text: &str);
}
