// Offender: an event handler running application logic itself.
pub fn on_session_renamed() -> bool {
    crate::application::services::rename_policy::allowed()
}
