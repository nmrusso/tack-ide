pub struct SqliteSessionRepository;

// Its port lives in the domain (`repository-ports-in-domain`).
impl crate::domain::repositories::session_repository::SessionRepository for SqliteSessionRepository {}
