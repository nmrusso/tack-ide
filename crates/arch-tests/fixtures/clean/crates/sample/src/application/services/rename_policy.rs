use crate::domain::model::session::Session;

pub fn allowed(_session: &Session) -> bool {
    true
}
