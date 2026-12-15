/// An OS notification about a session: its title (the session's name) and body (why it asks
/// for attention, in the user's language). Clicking it brings `session_id` to the front.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttentionNotice {
    pub session_id: String,
    pub title: String,
    pub body: String,
}
