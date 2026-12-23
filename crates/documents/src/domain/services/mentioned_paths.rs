//! The paths of documents an agent's answer names: in backticks, as a link, quoted, on a line of
//! their own or in the text. The answer is untrusted and may be huge: only its end is read, a
//! path is short and no more than `MAX_PATHS` are told. Whether a file is there is asked later.

use std::path::Path;

use crate::domain::services::path_text::{percent_decoded, spellings};
use crate::domain::types::document_kind::DocumentKind;

/// How much of an answer is read, in bytes: its end, where the result is told.
pub(crate) const MAX_TEXT: usize = 256 * 1024;

/// The most paths taken from one answer.
pub(crate) const MAX_PATHS: usize = 100;

/// The longest path between two marks (quotes, a link's parentheses), in bytes.
const MAX_BETWEEN_MARKS: usize = 1024;

/// The most places of one answer looked at for a path: many more than a real one has.
const MAX_TRIES: usize = 20_000;

/// The marks a path with spaces may be between.
const QUOTES: [(char, char); 5] = [('"', '"'), ('\'', '\''), ('“', '”'), ('‘', '’'), ('«', '»')];

/// The paths `answer` names, in the order it names them, none twice; only what has a document's
/// extension.
pub(crate) fn mentioned_paths(answer: &str) -> Vec<String> {
    let mut paths = Mentions::default();
    for line in end_of(answer, MAX_TEXT).lines() {
        if paths.is_full() {
            break;
        }
        whole_line(line, &mut paths);
        // Odd pieces are between backticks.
        for (index, piece) in line.split('`').enumerate() {
            if index % 2 == 1 && piece.len() <= MAX_BETWEEN_MARKS {
                paths.add(piece);
            }
            links(piece, &mut paths);
            quoted(piece, &mut paths);
            words(piece, &mut paths);
        }
    }
    paths.found
}

/// The paths found so far, and how much was looked at for them.
#[derive(Default)]
struct Mentions {
    found: Vec<String>,
    tries: usize,
}

impl Mentions {
    /// Nothing more is looked for.
    fn is_full(&self) -> bool {
        self.found.len() >= MAX_PATHS || self.tries >= MAX_TRIES
    }

    /// Another place is looked at.
    fn count(&mut self) {
        self.tries += 1;
    }

    /// Takes `text` when one of its spellings is a document's path.
    fn add(&mut self, text: &str) {
        if self.is_full() || !text.contains('.') {
            return;
        }
        self.count();
        let document = spellings(text)
            .into_iter()
            .find(|spelling| DocumentKind::of(Path::new(spelling)).is_some());
        if let Some(document) = document
            && !self.found.contains(&document)
        {
            self.found.push(document);
        }
    }
}

/// The last `max` bytes of `text`, from a whole character.
fn end_of(text: &str, max: usize) -> &str {
    let mut start = text.len().saturating_sub(max);
    while !text.is_char_boundary(start) {
        start += 1;
    }
    text.get(start..).unwrap_or_default()
}

/// A line that is only a path, maybe an item of a list: it may hold spaces.
fn whole_line(line: &str, paths: &mut Mentions) {
    let line = line.trim();
    if line.len() > MAX_BETWEEN_MARKS {
        return;
    }
    let item = line
        .trim_start_matches(|c: char| {
            c.is_ascii_digit() || matches!(c, '-' | '*' | '+' | '.' | ')')
        })
        .trim_start();
    if item.starts_with(['/', '~']) || item.as_bytes().get(1) == Some(&b':') {
        paths.add(item);
    }
}

/// The targets of the Markdown links and images: `[text](path)`, `![alt](<path> "title")`.
fn links(text: &str, paths: &mut Mentions) {
    for (start, mark) in text.match_indices("](") {
        if paths.is_full() {
            return;
        }
        paths.count();
        let Some(rest) = text.get(start + mark.len()..) else {
            continue;
        };
        let Some(target) = link_target(up_to(rest, MAX_BETWEEN_MARKS)) else {
            continue;
        };
        if let Some(decoded) = percent_decoded(target) {
            paths.add(&decoded);
        }
        paths.add(target);
    }
}

/// The path of a link whose `(` was just passed.
fn link_target(rest: &str) -> Option<&str> {
    let rest = rest.trim_start();
    if let Some(bracketed) = rest.strip_prefix('<') {
        return bracketed.split_once('>').map(|(target, _)| target);
    }
    let mut depth = 0_usize;
    let end = rest.char_indices().find_map(|(index, character)| {
        match character {
            '(' => depth += 1,
            ')' if depth == 0 => return Some(index),
            ')' => depth -= 1,
            _ => {}
        }
        None
    })?;
    let target = rest.get(..end)?;
    // `path "title"`
    let titled = [" \"", " '"]
        .iter()
        .find_map(|quote| target.split_once(quote).map(|(path, _)| path));
    Some(titled.unwrap_or(target).trim())
}

/// What is between quotes that open a word.
fn quoted(text: &str, paths: &mut Mentions) {
    let mut opens_a_word = true;
    let mut skip_to = 0;
    for (index, character) in text.char_indices() {
        if paths.is_full() {
            return;
        }
        let quote = QUOTES.iter().find(|(open, _)| *open == character);
        if index >= skip_to
            && opens_a_word
            && let Some((_, close)) = quote
        {
            paths.count();
            let inside = index + character.len_utf8();
            let rest = up_to(text.get(inside..).unwrap_or_default(), MAX_BETWEEN_MARKS);
            if let Some(end) = rest.find(*close) {
                paths.add(rest.get(..end).unwrap_or_default());
                skip_to = inside + end + close.len_utf8();
            }
        }
        opens_a_word =
            character.is_whitespace() || matches!(character, '(' | '[' | '=' | ':' | ',');
    }
}

/// Every word, whole and then cut at what cannot be in a path left bare.
fn words(text: &str, paths: &mut Mentions) {
    for word in text.split_whitespace() {
        if paths.is_full() {
            return;
        }
        if !word.contains('.') || word.len() > MAX_BETWEEN_MARKS {
            continue;
        }
        paths.add(word);
        // An address is not cut: its end would look like a path of its own.
        if word.contains("://") {
            continue;
        }
        for part in word.split(|c: char| {
            matches!(
                c,
                '"' | '\''
                    | '“'
                    | '”'
                    | '‘'
                    | '’'
                    | '«'
                    | '»'
                    | '<'
                    | '>'
                    | '('
                    | ')'
                    | '['
                    | ']'
                    | '{'
                    | '}'
                    | '|'
                    | ','
                    | ';'
                    | '*'
                    | '='
            )
        }) {
            paths.add(part);
            // `Saved:/tmp/a.png`, not a drive (`C:/a.png`).
            if let Some((label, path)) = part.split_once(":/")
                && label.len() > 1
            {
                paths.add(&format!("/{path}"));
            }
        }
    }
}

/// The first `max` bytes of `text` at most, whole characters only.
fn up_to(text: &str, max: usize) -> &str {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.get(..end).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn named(answer: &str) -> Vec<String> {
        mentioned_paths(answer)
    }

    #[test]
    fn paths_in_the_text_in_backticks_and_as_links_are_named() {
        for (answer, expected) in [
            ("Saved to /tmp/a.png.", "/tmp/a.png"),
            ("See ~/shots/a.png, then go on", "~/shots/a.png"),
            ("I wrote docs/plan.md", "docs/plan.md"),
            ("Open `docs/plan.md`", "docs/plan.md"),
            ("Open `/tmp/my shot.png` now", "/tmp/my shot.png"),
            ("[the plan](docs/plan.md)", "docs/plan.md"),
            ("![shot](/tmp/a.png \"A title\")", "/tmp/a.png"),
            ("[shot](</tmp/my shot.png>)", "/tmp/my shot.png"),
            ("[shot](/tmp/my%20shot.png)", "/tmp/my shot.png"),
            ("[`a.png`](/tmp/shot(1).png)", "/tmp/shot(1).png"),
            ("<file:///tmp/a.png>", "/tmp/a.png"),
            ("It is at \"/tmp/my shot.png\"", "/tmp/my shot.png"),
            ("don't miss '/tmp/my shot.png'", "/tmp/my shot.png"),
            ("Está en «/tmp/mi foto.png»", "/tmp/mi foto.png"),
            ("- /tmp/my shot.png", "/tmp/my shot.png"),
            ("2. ~/my shot.png", "~/my shot.png"),
            ("docs/plan.md:12:3 is wrong", "docs/plan.md"),
            ("docs/plan.md#L12", "docs/plan.md"),
            ("**docs/plan.md**", "docs/plan.md"),
            ("| shot | /tmp/a.png |", "/tmp/a.png"),
            ("(see docs/plan.md)", "docs/plan.md"),
            ("Saved:/tmp/a.png", "/tmp/a.png"),
            ("--out=/tmp/a.png", "/tmp/a.png"),
            ("C:\\shots\\a.png", "C:\\shots\\a.png"),
        ] {
            assert!(
                named(answer).iter().any(|path| path == expected),
                "{answer}: {:?}",
                named(answer)
            );
        }
    }

    #[test]
    fn code_configuration_and_web_addresses_are_not_named() {
        for answer in [
            "Changed src/main.rs and package.json",
            "See https://example.com/a.png",
            "[site](https://example.com/guide.md)",
            "It is done. Nothing else",
            "file://host/a.png",
            "",
        ] {
            assert!(named(answer).is_empty(), "{answer}: {:?}", named(answer));
        }
    }

    #[test]
    fn paths_come_in_the_order_they_are_named_and_once() {
        assert_eq!(
            named("`b.png`, `a.png` and b.png\n- c.md"),
            ["b.png", "a.png", "c.md"]
        );
    }

    #[test]
    fn a_huge_answer_is_read_from_its_end_and_gives_so_many_paths() {
        let long = format!("first.png {} last.png", "ñ ".repeat(MAX_TEXT));
        assert_eq!(named(&long), ["last.png"]);

        let many: String = (0..MAX_PATHS * 3).map(|n| format!("{n}.png ")).collect();
        assert_eq!(named(&many).len(), MAX_PATHS);
    }

    #[test]
    fn marks_that_never_close_do_not_make_it_slow() {
        for mark in ["](", "'", " \"", "`", " «", "a.md(", "](("] {
            let started = Instant::now();
            named(&mark.repeat(MAX_TEXT));
            assert!(started.elapsed() < Duration::from_secs(2), "{mark:?}");
        }
    }
}
