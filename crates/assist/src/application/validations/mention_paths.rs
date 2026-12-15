use crate::domain::model::assist_request::AssistRequest;
use crate::domain::types::assist_error::AssistError;

/// The mentioned paths, without their `@`, blank ones and repeats (in order); at most
/// `AssistRequest::MAX_MENTIONS`.
pub(crate) fn mention_paths(mentions: &[String]) -> Result<Vec<String>, AssistError> {
    let mut paths: Vec<String> = Vec::new();
    for mention in mentions {
        let path = mention.trim();
        let path = path.strip_prefix('@').unwrap_or(path).trim();
        if !path.is_empty() && !paths.iter().any(|known| known == path) {
            paths.push(path.to_owned());
        }
    }
    if paths.len() > AssistRequest::MAX_MENTIONS {
        return Err(AssistError::invalid_input(
            "mentions",
            format!(
                "at most {} files can be mentioned",
                AssistRequest::MAX_MENTIONS
            ),
        ));
    }
    Ok(paths)
}
