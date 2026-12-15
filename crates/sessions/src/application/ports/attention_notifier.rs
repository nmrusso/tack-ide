use crate::domain::types::attention_notice::AttentionNotice;

/// Port: shows the user an OS notification about a session (implemented by a gateway).
pub trait AttentionNotifier: Send + Sync {
    /// Shows `notice`; it never fails the caller (a notification that cannot be shown is
    /// logged).
    fn notify(&self, notice: AttentionNotice);
}
