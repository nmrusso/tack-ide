use std::collections::HashMap;

use shared::Id;

use super::super::types::session_status::SessionStatus;

pub struct Session {
    pub id: Id<Session>,
    pub status: SessionStatus,
    pub tags: HashMap<String, String>,
}

impl Session {
    pub fn is_waiting_for_user(&self) -> bool {
        matches!(self.status, crate::domain::types::session_status::SessionStatus::Waiting)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits() {
        let _ = Session::is_waiting_for_user;
    }
}
