use crate::domain::types::file_limits::{DEFAULT_FIND_LIMIT, MAX_FIND_LIMIT};

/// How many results a search returns: the default for 0, at most the cap.
pub(crate) fn find_limit(requested: u32) -> usize {
    match requested {
        0 => DEFAULT_FIND_LIMIT,
        limit => (limit as usize).min(MAX_FIND_LIMIT),
    }
}
