use crate::domain::types::silence_notice::SilenceNotice;

/// Port: shows the user an OS notification about a silent subagent (implemented by a gateway).
pub trait SilenceNotifier: Send + Sync {
    /// Shows `notice`; it never fails the caller (one that cannot be shown is logged).
    fn notify(&self, notice: SilenceNotice);
}
