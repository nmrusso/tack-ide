use crate::domain::model::session::Session;

pub trait SessionRepository: Send + Sync {
    fn save(&self, session: &Session);
}
