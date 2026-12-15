/// An OS notification about a silent subagent: its title (what the subagent was doing) and body
/// (in the user's language).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SilenceNotice {
    pub session_id: String,
    pub agent_id: String,
    pub title: String,
    pub body: String,
}
