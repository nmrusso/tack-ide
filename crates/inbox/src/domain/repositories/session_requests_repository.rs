use shared::SessionId;

use crate::domain::model::session_requests::SessionRequests;

/// Port: where each session's pending requests live (in memory: a waiting hook only lives as
/// long as the app's connection to it).
pub(crate) trait SessionRequestsRepository: Send + Sync {
    fn get(&self, session_id: SessionId) -> Option<SessionRequests>;
    fn save(&self, requests: SessionRequests);
    fn all(&self) -> Vec<SessionRequests>;
    fn remove(&self, session_id: SessionId);
}
