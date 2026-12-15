//! Shortens a text from a repository before it is kept.

use std::borrow::Cow;

/// What a shortened text ends with.
const MARK: char = '…';

/// `text` whole when it has at most `max_chars` characters; else (`Owned`) its beginning, cut
/// between two characters and ending in `…`, `max_chars` long at most.
pub(crate) fn clip(text: &str, max_chars: usize) -> Cow<'_, str> {
    let mut ends = text.char_indices().map(|(index, _)| index);
    let Some(end) = ends.nth(max_chars.saturating_sub(1)) else {
        return Cow::Borrowed(text);
    };
    if ends.next().is_none() {
        return Cow::Borrowed(text);
    }
    let mut clipped = text[..end].trim_end().to_owned();
    clipped.push(MARK);
    Cow::Owned(clipped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_that_fits_is_left_alone() {
        for text in ["", "abc", "abcde", "ñandú"] {
            assert!(matches!(clip(text, 5), Cow::Borrowed(same) if same == text));
        }
    }

    #[test]
    fn a_longer_text_is_cut_between_characters_and_marked() {
        assert_eq!(clip("abcdef", 5), "abcd…");
        assert_eq!(clip("ñandúes", 5), "ñand…");
        assert_eq!(clip("🚀🚀🚀🚀", 3), "🚀🚀…");
    }

    #[test]
    fn no_space_is_left_before_the_mark() {
        assert_eq!(clip("one two three", 5), "one…");
    }
}
