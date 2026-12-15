use crate::domain::model::session_name::SessionName;
use crate::domain::types::session_error::SessionError;

/// The name typed in the new-session dialog: none, or blank, means no name; anything else must
/// be a valid `SessionName`.
pub(crate) fn optional_session_name(
    raw: Option<&str>,
) -> Result<Option<SessionName>, SessionError> {
    match raw.map(str::trim).filter(|name| !name.is_empty()) {
        Some(name) => SessionName::new(name).map(Some),
        None => Ok(None),
    }
}
