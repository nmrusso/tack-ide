//! The characters a text can hold without showing them: they hide text from the reader or
//! reorder what is seen, while the agent reads them.

/// Invisible characters, as inclusive ranges. Control characters are not here: they are dropped
/// or encoded before a text is shown. Variation selectors 1–16 are left out: emoji use them.
const INVISIBLE: [(char, char); 14] = [
    // Soft hyphen.
    ('\u{ad}', '\u{ad}'),
    // Arabic letter mark (bidirectional).
    ('\u{61c}', '\u{61c}'),
    // Hangul fillers.
    ('\u{115f}', '\u{1160}'),
    ('\u{180e}', '\u{180e}'),
    // Zero-width characters and bidirectional marks.
    ('\u{200b}', '\u{200f}'),
    // Line and paragraph separators, bidirectional embeddings and overrides.
    ('\u{2028}', '\u{202e}'),
    // Word joiner, invisible operators, bidirectional isolates.
    ('\u{2060}', '\u{206f}'),
    ('\u{3164}', '\u{3164}'),
    // Zero-width no-break space (byte order mark).
    ('\u{feff}', '\u{feff}'),
    ('\u{ffa0}', '\u{ffa0}'),
    // Interlinear annotations.
    ('\u{fff9}', '\u{fffb}'),
    // Musical formatting.
    ('\u{1d173}', '\u{1d17a}'),
    // Tags.
    ('\u{e0000}', '\u{e007f}'),
    // Variation selectors supplement.
    ('\u{e0100}', '\u{e01ef}'),
];

pub(crate) fn is_invisible(character: char) -> bool {
    INVISIBLE
        .iter()
        .any(|(first, last)| (*first..=*last).contains(&character))
}

/// `text` on one line with every control and invisible character written as its escape (`\n`,
/// `\u{202e}`), so it reads as what it holds.
pub(crate) fn made_visible(text: &str) -> String {
    let mut visible = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '\n' => visible.push_str("\\n"),
            '\r' => visible.push_str("\\r"),
            '\t' => visible.push_str("\\t"),
            hidden if hidden.is_control() || is_invisible(hidden) => {
                visible.extend(hidden.escape_unicode());
            }
            shown => visible.push(shown),
        }
    }
    visible
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bidirectional_zero_width_and_tag_characters_are_invisible() {
        for hidden in ['\u{202e}', '\u{2066}', '\u{200b}', '\u{feff}', '\u{e0041}'] {
            assert!(is_invisible(hidden), "{}", hidden.escape_unicode());
        }
        for shown in ['a', ' ', 'é', '漢', '\u{fe0f}', '🦀'] {
            assert!(!is_invisible(shown), "{}", shown.escape_unicode());
        }
    }

    #[test]
    fn control_and_invisible_characters_are_written_as_escapes() {
        assert_eq!(
            made_visible("a\nb\r\tc\u{1b}d\u{85}e\u{202e}f g"),
            "a\\nb\\r\\tc\\u{1b}d\\u{85}e\\u{202e}f g"
        );
    }
}
