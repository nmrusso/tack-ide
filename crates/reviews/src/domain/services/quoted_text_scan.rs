//! Finds what is worth a warning in the text a review quotes. It changes nothing: whether a CLI
//! expands an `@path` inside a pasted prompt is the CLI's business, so the user is told.

use crate::domain::services::invisible_characters::{is_invisible, made_visible};
use crate::domain::types::quoted_text_warnings::QuotedTextWarnings;

/// The longest file extension that makes a name without folders a path (`@notes.yaml`), so a
/// decorator (`@pytest.fixture`) is not one.
const MAX_EXTENSION: usize = 4;

pub(crate) fn scan<'a>(quoted: impl IntoIterator<Item = &'a str>) -> QuotedTextWarnings {
    let mut warnings = QuotedTextWarnings::default();
    for text in quoted {
        warnings
            .invisible_characters
            .extend(text.chars().filter(|c| is_invisible(*c)));
        warnings
            .path_references
            .extend(path_references(text).map(|path| made_visible(&format!("@{path}"))));
    }
    warnings
}

fn path_references(text: &str) -> impl Iterator<Item = &str> {
    text.match_indices('@')
        .filter(|(at, _)| !is_inside_a_word(&text[..*at]))
        .map(|(at, sign)| referenced(&text[at + sign.len()..]))
        .filter(|name| looks_like_a_path(name))
}

/// Whether an `@` after `before` belongs to what precedes it: an address (`me@example.com`), or
/// a folder of a path (`node_modules/@types`).
fn is_inside_a_word(before: &str) -> bool {
    before
        .strip_suffix('/')
        .unwrap_or(before)
        .ends_with(|c: char| c.is_alphanumeric() || c == '_')
}

/// What an `@` followed by `after` names: up to the next blank or quote, or between quotes
/// (`@"a b.md"`), without the punctuation of the sentence around it.
fn referenced(after: &str) -> &str {
    if let Some(quoted) = after.strip_prefix('"') {
        return quoted.split(['"', '\n']).next().unwrap_or(quoted);
    }
    after
        .split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '`'))
        .next()
        .unwrap_or(after)
        .trim_end_matches([')', ']', '}', '>', ',', ';', ':', '.', '!', '?'])
}

/// With a folder, from the home folder, hidden, or with a short file extension (a `#L10` after
/// it aside).
fn looks_like_a_path(name: &str) -> bool {
    let file = name.split('#').next().unwrap_or(name);
    name.contains(['/', '\\'])
        || name.starts_with(['~', '.'])
        || file.rsplit_once('.').is_some_and(|(_, extension)| {
            (1..=MAX_EXTENSION).contains(&extension.len())
                && extension.chars().all(|c| c.is_ascii_alphanumeric())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn references(text: &str) -> Vec<String> {
        scan([text]).path_references.into_iter().collect()
    }

    #[test]
    fn references_to_files_are_found_wherever_they_are() {
        for (text, reference) in [
            ("// see @/etc/hosts", "@/etc/hosts"),
            ("//@/etc/hosts", "@/etc/hosts"),
            ("(@~/notes/a.md).", "@~/notes/a.md"),
            ("notes @~/outside/marker.txt .md", "@~/outside/marker.txt"),
            ("@../../secret", "@../../secret"),
            ("read @.env, then", "@.env"),
            ("@README.md", "@README.md"),
            ("@src/a.rs#L10-20", "@src/a.rs#L10-20"),
            ("@a.rs#L10", "@a.rs#L10"),
            ("see @\"my notes/a b.md\" now", "@my notes/a b.md"),
            ("日本 @/etc/hosts", "@/etc/hosts"),
            ("@/a\u{200b}b", "@/a\\u{200b}b"),
        ] {
            assert_eq!(references(text), [reference], "{text}");
        }
    }

    #[test]
    fn addresses_decorators_and_folders_named_with_an_at_are_not_references() {
        for text in [
            "me@example.com",
            "git@example.com:org/repo.git",
            "@Override",
            "@pytest.fixture",
            "@app.get(\"/users\")",
            "/** @param {string} name */",
            "node_modules/@types/node",
            "@@ -1,2 +1,2 @@",
            "a @ b",
            "@",
        ] {
            assert_eq!(references(text), Vec::<String>::new(), "{text}");
        }
    }

    #[test]
    fn each_finding_is_reported_once_over_every_text() {
        let warnings = scan(["@a/b x\u{202e}", "@a/b", "\u{202e}\u{e0041}"]);

        assert_eq!(
            warnings,
            QuotedTextWarnings {
                path_references: ["@a/b".to_owned()].into(),
                invisible_characters: ['\u{202e}', '\u{e0041}'].into(),
            }
        );
    }
}
