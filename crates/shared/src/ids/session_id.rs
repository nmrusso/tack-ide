use crate::ids::id::Id;

/// Tags the id of an agent session. Uninhabited: it only tags the id.
///
/// It lives in the kernel, not in the Sessions module, because the modules the Sessions module
/// depends on (Terminal, Provider) name sessions too: the terminal a session runs in, the
/// session a provider's activity belongs to.
#[derive(Debug)]
pub enum SessionMarker {}

/// Id of an agent session, the one type every module uses. Its text form is the one stored, sent
/// to the UI and given to the session's processes as `TACK_SESSION_ID`.
pub type SessionId = Id<SessionMarker>;
