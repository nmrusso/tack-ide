//! Text the app did not write (a repository's, an agent's) inside Markdown delimiters it cannot
//! close, whatever it holds.

use crate::domain::services::invisible_characters::made_visible;

/// `text` as one code span: on one line (line breaks, control and invisible characters written
/// as escapes), between delimiters longer than any run of backticks in it.
pub(crate) fn code_span(text: &str) -> String {
    let text = made_visible(text);
    let delimiter = "`".repeat(longest_backtick_run(&text) + 1);
    // A backtick next to the delimiter would be part of it, and Markdown drops one space from
    // each end of a span that has both: a space of padding keeps the text whole.
    let needs_padding = text.is_empty()
        || text.starts_with('`')
        || text.ends_with('`')
        || (text.starts_with(' ') && text.ends_with(' '));
    let padding = if needs_padding { " " } else { "" };
    format!("{delimiter}{padding}{text}{padding}{delimiter}")
}

/// `text` as it is, in a code block whose fence is longer than any run of backticks in it.
pub(crate) fn code_block(text: &str) -> String {
    let fence = "`".repeat((longest_backtick_run(text) + 1).max(3));
    format!("{fence}\n{text}\n{fence}")
}

fn longest_backtick_run(text: &str) -> usize {
    text.split(|c| c != '`').map(str::len).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_span_is_longer_than_any_backtick_run_inside() {
        assert_eq!(code_span("src/a.rs:1"), "`src/a.rs:1`");
        assert_eq!(code_span("a`b``c"), "```a`b``c```");
        assert_eq!(code_span("`a"), "`` `a ``");
        assert_eq!(code_span("a`"), "`` a` ``");
        assert_eq!(code_span(" a "), "`  a  `");
        assert_eq!(code_span(""), "`  `");
    }

    #[test]
    fn a_span_stays_on_one_line() {
        assert_eq!(code_span("a\n\n# b\u{2028}c"), "`a\\n\\n# b\\u{2028}c`");
    }

    #[test]
    fn a_block_keeps_its_text_and_cannot_be_closed_by_it() {
        assert_eq!(code_block("a\n\tb"), "```\na\n\tb\n```");
        assert_eq!(code_block("use ```rust"), "````\nuse ```rust\n````");
    }
}
