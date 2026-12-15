use std::fmt;

use crate::domain::types::review_error::ReviewError;

/// What a review comment says: trimmed, not empty, at most `MAX_CHARS` characters.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CommentBody(String);

impl CommentBody {
    pub const MAX_CHARS: usize = 10_000;

    pub fn new(text: &str) -> Result<Self, ReviewError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(ReviewError::EmptyBody);
        }
        if text.chars().count() > Self::MAX_CHARS {
            return Err(ReviewError::BodyTooLong {
                max: Self::MAX_CHARS,
            });
        }
        Ok(Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CommentBody {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_trimmed_not_empty_and_bounded() {
        assert_eq!(
            CommentBody::new("  use a guard \n")
                .expect("valid")
                .as_str(),
            "use a guard"
        );
        assert_eq!(CommentBody::new(" \n "), Err(ReviewError::EmptyBody));
        assert_eq!(
            CommentBody::new(&"x".repeat(CommentBody::MAX_CHARS + 1)),
            Err(ReviewError::BodyTooLong {
                max: CommentBody::MAX_CHARS
            })
        );
    }
}
