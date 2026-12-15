// Allowed: the trait written with its full path, under a generic impl.
use std::marker::PhantomData;

use crate::domain::model::session::Session;

pub struct InMemorySessionRepository<T> {
    marker: PhantomData<T>,
}

impl<T: Send + Sync> crate::domain::repositories::session_repository::SessionRepository
    for InMemorySessionRepository<T>
{
    fn save(&self, _session: &Session) {
        let _ = &self.marker;
    }
}
