/// The YAML frontmatter of a Markdown definition (`---` … `---` at the top), read tolerantly:
/// a subset of YAML that covers what skills, commands and agents use — `key: value` pairs at
/// the top level with plain, quoted, flow-list (`[a, b]`), block-list (`- a`) and block-scalar
/// (`|`, `>`) values. Every value is kept as text (lists joined with `, `); nested maps are
/// flattened to `key: value, …`. Lines it cannot read are skipped, never an error. Keys keep
/// their order; a repeated key keeps its last value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Frontmatter {
    entries: Vec<(String, String)>,
}

impl Frontmatter {
    /// The frontmatter of `text` and the body after it. Without an opening `---` on the first
    /// line, or without a closing `---` (or `...`), there is no frontmatter and the body is all
    /// of `text`.
    pub fn split(text: &str) -> (Self, &str) {
        let text = Self::without_bom(text);
        let mut lines = text.split_inclusive('\n');
        let Some(first) = lines.next() else {
            return (Self::default(), text);
        };
        if first.trim_end() != "---" {
            return (Self::default(), text);
        }
        let mut offset = first.len();
        let mut yaml = Vec::new();
        for line in lines {
            offset += line.len();
            let content = line.trim_end_matches(['\n', '\r']);
            if matches!(content.trim_end(), "---" | "...") {
                return (Self::parse(&yaml), &text[offset..]);
            }
            yaml.push(content);
        }
        (Self::default(), text)
    }

    /// `text` starts a frontmatter (its first line is `---`), closed or not.
    pub fn opens(text: &str) -> bool {
        Self::without_bom(text)
            .split_inclusive('\n')
            .next()
            .is_some_and(|first| first.trim_end() == "---")
    }

    /// `text` without the byte order mark it may start with.
    pub fn without_bom(text: &str) -> &str {
        text.strip_prefix('\u{feff}').unwrap_or(text)
    }

    /// The value of `key`.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }

    /// Every `(key, value)`, in the file's order.
    pub fn entries(&self) -> &[(String, String)] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn insert(&mut self, key: String, value: String) {
        match self.entries.iter_mut().find(|(name, _)| *name == key) {
            Some(entry) => entry.1 = value,
            None => self.entries.push((key, value)),
        }
    }

    fn parse(lines: &[&str]) -> Self {
        let mut frontmatter = Self::default();
        let mut index = 0;
        while index < lines.len() {
            let line = lines[index];
            index += 1;
            if is_blank_or_comment(line) || starts_indented(line) {
                continue;
            }
            let Some((key, rest)) = line.split_once(':') else {
                continue;
            };
            let key = unquote(key.trim());
            if key.is_empty() || key.starts_with('-') {
                continue;
            }
            let rest = rest.trim();
            // What belongs to this key: indented lines (and, for an empty value, a block list
            // at the key's own indentation).
            let start = index;
            while index < lines.len() {
                let next = lines[index];
                let continues = next.trim().is_empty()
                    || starts_indented(next)
                    || (rest.is_empty() && is_list_item(next.trim_start()));
                if !continues {
                    break;
                }
                index += 1;
            }
            let mut block = &lines[start..index];
            while let Some((last, before)) = block.split_last() {
                if !last.trim().is_empty() {
                    break;
                }
                block = before;
            }
            let value = if key == "argument-hint" && block.is_empty() {
                // Shown to the user as written (`[file] [line]` is a hint, not a list).
                unquote(strip_comment(rest))
            } else {
                value(rest, block)
            };
            frontmatter.insert(key, value);
        }
        frontmatter
    }
}

fn is_blank_or_comment(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.is_empty() || trimmed.starts_with('#')
}

fn starts_indented(line: &str) -> bool {
    line.starts_with([' ', '\t'])
}

fn is_list_item(trimmed: &str) -> bool {
    trimmed == "-" || trimmed.starts_with("- ")
}

/// The text of a value whose first line is `rest` and whose continuation lines are `block`.
fn value(rest: &str, block: &[&str]) -> String {
    if rest.starts_with(['|', '>']) {
        return block_scalar(rest.starts_with('|'), block);
    }
    if rest.is_empty() {
        let items: Vec<&str> = block
            .iter()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .collect();
        if !items.is_empty() && items.iter().all(|item| is_list_item(item)) {
            return items
                .iter()
                .map(|item| unquote(item.trim_start_matches('-').trim()))
                .filter(|item| !item.is_empty())
                .collect::<Vec<_>>()
                .join(", ");
        }
        // A nested map (or anything else): its lines, flattened.
        return items.join(", ");
    }
    if let Some(inner) = rest
        .strip_prefix('[')
        .and_then(|inner| inner.strip_suffix(']'))
        .filter(|inner| !inner.contains(['[', ']']))
    {
        return split_flow(inner)
            .into_iter()
            .map(|item| unquote(item.trim()))
            .filter(|item| !item.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
    }
    let continuation = block
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty());
    if rest.starts_with(['"', '\'']) {
        // A quoted scalar may run over several lines (folded with spaces).
        let joined = std::iter::once(rest)
            .chain(continuation)
            .collect::<Vec<_>>()
            .join(" ");
        return unquote(&joined);
    }
    std::iter::once(strip_comment(rest))
        .chain(continuation.map(strip_comment))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A `|` (literal) or `>` (folded) block, its common indentation removed, without the final
/// line break.
fn block_scalar(literal: bool, block: &[&str]) -> String {
    let indent = block
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    let lines: Vec<&str> = block
        .iter()
        .map(|line| line.get(indent..).unwrap_or("").trim_end())
        .collect();
    if literal {
        return lines.join("\n");
    }
    let mut folded = String::new();
    let mut previous_blank = true;
    for line in lines {
        if line.is_empty() {
            folded.push('\n');
            previous_blank = true;
        } else {
            if !previous_blank {
                folded.push(' ');
            }
            folded.push_str(line);
            previous_blank = false;
        }
    }
    folded.trim_end().to_owned()
}

/// A plain scalar without its trailing ` # comment`.
fn strip_comment(plain: &str) -> &str {
    plain.find(" #").map_or(plain, |at| &plain[..at]).trim_end()
}

/// Items of a flow list's inside, split at commas outside quotes.
fn split_flow(inner: &str) -> Vec<&str> {
    let mut items = Vec::new();
    let mut quote = None;
    let mut start = 0;
    for (at, character) in inner.char_indices() {
        match (quote, character) {
            (None, '"' | '\'') => quote = Some(character),
            (Some(open), _) if open == character => quote = None,
            (None, ',') => {
                items.push(&inner[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    items.push(&inner[start..]);
    items
}

/// A scalar without its quotes: `"…"` with its escapes resolved, `'…'` with `''` as `'`;
/// anything else as is.
fn unquote(scalar: &str) -> String {
    let scalar = scalar.trim();
    if scalar.len() >= 2 && scalar.starts_with('"') && scalar.ends_with('"') {
        let inner = &scalar[1..scalar.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut characters = inner.chars();
        while let Some(character) = characters.next() {
            if character != '\\' {
                out.push(character);
                continue;
            }
            match characters.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            }
        }
        return out;
    }
    if scalar.len() >= 2 && scalar.starts_with('\'') && scalar.ends_with('\'') {
        return scalar[1..scalar.len() - 1].replace("''", "'");
    }
    scalar.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(text: &str) -> Frontmatter {
        Frontmatter::split(text).0
    }

    #[test]
    fn splits_the_frontmatter_from_the_body() {
        let (frontmatter, body) =
            Frontmatter::split("---\nname: review\ndescription: Reviews a diff\n---\n# Review\n");
        assert_eq!(frontmatter.get("name"), Some("review"));
        assert_eq!(frontmatter.get("description"), Some("Reviews a diff"));
        assert_eq!(body, "# Review\n");
    }

    #[test]
    fn text_without_frontmatter_is_all_body() {
        let (frontmatter, body) = Frontmatter::split("# Title\n\nname: not frontmatter\n");
        assert!(frontmatter.is_empty());
        assert_eq!(body, "# Title\n\nname: not frontmatter\n");
    }

    #[test]
    fn an_unclosed_frontmatter_is_body() {
        let (frontmatter, body) = Frontmatter::split("---\nname: x\nno end\n");
        assert!(frontmatter.is_empty());
        assert_eq!(body, "---\nname: x\nno end\n");
    }

    #[test]
    fn tolerates_crlf_a_bom_and_a_dots_terminator() {
        let (frontmatter, body) = Frontmatter::split("\u{feff}---\r\nname: x\r\n...\r\nbody\r\n");
        assert_eq!(frontmatter.get("name"), Some("x"));
        assert_eq!(body, "body\r\n");
    }

    #[test]
    fn keeps_key_order_and_the_last_of_a_repeated_key() {
        let frontmatter = parsed("---\nb: 1\na: 2\nb: 3\n---\n");
        assert_eq!(
            frontmatter.entries(),
            &[
                ("b".to_owned(), "3".to_owned()),
                ("a".to_owned(), "2".to_owned())
            ]
        );
    }

    #[test]
    fn reads_quoted_scalars() {
        let frontmatter = parsed(
            "---\na: \"Say \\\"hi\\\": now\"\nb: 'it''s: fine'\nargument-hint: \"[file] [line]\"\n---\n",
        );
        assert_eq!(frontmatter.get("a"), Some("Say \"hi\": now"));
        assert_eq!(frontmatter.get("b"), Some("it's: fine"));
        assert_eq!(frontmatter.get("argument-hint"), Some("[file] [line]"));
    }

    #[test]
    fn a_plain_value_keeps_colons_and_drops_a_trailing_comment() {
        let frontmatter = parsed("---\ndescription: Use when: X or Y # note\nmodel: opus\n---\n");
        assert_eq!(frontmatter.get("description"), Some("Use when: X or Y"));
        assert_eq!(frontmatter.get("model"), Some("opus"));
    }

    #[test]
    fn reads_flow_and_block_lists() {
        let frontmatter = parsed(
            "---\nallowed-tools: [Read, \"Bash(git diff:*)\", Grep]\ntools:\n  - Read\n  - 'Edit'\nskills:\n- a\n- b\n---\n",
        );
        assert_eq!(
            frontmatter.get("allowed-tools"),
            Some("Read, Bash(git diff:*), Grep")
        );
        assert_eq!(frontmatter.get("tools"), Some("Read, Edit"));
        assert_eq!(frontmatter.get("skills"), Some("a, b"));
    }

    #[test]
    fn an_argument_hint_is_kept_as_written_and_brackets_that_are_no_list_are_text() {
        let frontmatter =
            parsed("---\nargument-hint: [file] [line]\nnote: [a] b\nempty: []\n---\n");
        assert_eq!(frontmatter.get("argument-hint"), Some("[file] [line]"));
        assert_eq!(frontmatter.get("note"), Some("[a] b"));
        assert_eq!(frontmatter.get("empty"), Some(""));
    }

    #[test]
    fn reads_literal_and_folded_blocks() {
        let frontmatter = parsed(
            "---\nliteral: |\n  line one\n  line two\nfolded: >-\n  one\n  two\n\n  three\nafter: x\n---\n",
        );
        assert_eq!(frontmatter.get("literal"), Some("line one\nline two"));
        assert_eq!(frontmatter.get("folded"), Some("one two\nthree"));
        assert_eq!(frontmatter.get("after"), Some("x"));
    }

    #[test]
    fn folds_a_plain_value_continued_on_indented_lines() {
        let frontmatter =
            parsed("---\ndescription: Runs the gate\n  and explains failures.\n---\n");
        assert_eq!(
            frontmatter.get("description"),
            Some("Runs the gate and explains failures.")
        );
    }

    #[test]
    fn flattens_a_nested_map() {
        let frontmatter = parsed("---\nmetadata:\n  author: me\n  version: 2\nname: x\n---\n");
        assert_eq!(frontmatter.get("metadata"), Some("author: me, version: 2"));
        assert_eq!(frontmatter.get("name"), Some("x"));
    }

    #[test]
    fn skips_what_it_cannot_read() {
        let frontmatter = parsed("---\n# a comment\njust words\n: no key\nname: ok\n\n---\n");
        assert_eq!(
            frontmatter.entries(),
            &[("name".to_owned(), "ok".to_owned())]
        );
    }

    #[test]
    fn an_empty_value_is_empty_text() {
        let frontmatter = parsed("---\nmodel:\nname: x\n---\n");
        assert_eq!(frontmatter.get("model"), Some(""));
        assert_eq!(frontmatter.get("name"), Some("x"));
    }
}
