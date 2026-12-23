//! The paths a piece of text may spell, the most literal first: as written, without the
//! punctuation around it, without the line it points at (`a.md:12:3`, `a.md#L12`), and what a
//! `file://` address names.

/// The spellings of `text`, none twice; empty for an address that is not a local file's.
pub(crate) fn spellings(text: &str) -> Vec<String> {
    let text = unwrapped(text.trim());
    let mut spellings = Vec::new();
    let mut add = |spelling: &str| {
        if !spelling.is_empty() && !spellings.iter().any(|known| known == spelling) {
            spellings.push(spelling.to_owned());
        }
    };
    let local;
    let text = match file_address(text) {
        Address::None => text,
        Address::Local(path) => {
            local = path;
            local.as_str()
        }
        Address::Elsewhere => return spellings,
    };
    add(text);
    let clean = without_punctuation(text);
    add(clean);
    add(without_line(text));
    add(without_punctuation(without_line(clean)));
    spellings
}

/// `text` with its `%XX` decoded; `None` when it has none, or what they say is not text.
pub(crate) fn percent_decoded(text: &str) -> Option<String> {
    if !text.contains('%') {
        return None;
    }
    let mut decoded = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let [first, after @ ..] = rest {
        let escaped = match (first, after) {
            (b'%', [high, low, ..]) => hex(*high).zip(hex(*low)),
            _ => None,
        };
        if let Some((high, low)) = escaped {
            decoded.push(high * 16 + low);
            rest = after.get(2..).unwrap_or_default();
        } else {
            decoded.push(*first);
            rest = after;
        }
    }
    String::from_utf8(decoded)
        .ok()
        .filter(|decoded| decoded != text)
}

fn hex(digit: u8) -> Option<u8> {
    char::from(digit)
        .to_digit(16)
        .and_then(|digit| u8::try_from(digit).ok())
}

/// What an address (`scheme://…`) names.
enum Address {
    /// It is not an address.
    None,
    /// A file of this machine.
    Local(String),
    /// Another machine's file, or another scheme.
    Elsewhere,
}

fn file_address(text: &str) -> Address {
    let Some((scheme, rest)) = text.split_once("://") else {
        return Address::None;
    };
    if !scheme.eq_ignore_ascii_case("file") {
        return Address::Elsewhere;
    }
    let path = rest.strip_prefix("localhost").unwrap_or(rest);
    if !path.starts_with('/') {
        return Address::Elsewhere;
    }
    let path = path.split(['#', '?']).next().unwrap_or(path);
    let path = percent_decoded(path).unwrap_or_else(|| path.to_owned());
    // `file:///C:/a.png`: the path starts at the drive.
    let on_a_drive =
        matches!(path.as_bytes(), [b'/', drive, b':', ..] if drive.is_ascii_alphabetic());
    Address::Local(if on_a_drive {
        path.trim_start_matches('/').to_owned()
    } else {
        path
    })
}

/// Without the pair of quotes or brackets around it.
fn unwrapped(text: &str) -> &str {
    const PAIRS: [(char, char); 8] = [
        ('`', '`'),
        ('"', '"'),
        ('\'', '\''),
        ('“', '”'),
        ('‘', '’'),
        ('«', '»'),
        ('<', '>'),
        ('(', ')'),
    ];
    PAIRS
        .iter()
        .find_map(|(open, close)| text.strip_prefix(*open)?.strip_suffix(*close))
        .unwrap_or(text)
}

/// Without the punctuation of the sentence it is in, nor what opens before it.
fn without_punctuation(text: &str) -> &str {
    text.trim_start_matches(['(', '[', '{', '<', '"', '\'', '`', '*', '“', '‘', '«'])
        .trim_end_matches([
            '.', ',', ';', ':', '!', '?', ')', ']', '}', '>', '"', '\'', '`', '*', '”', '’', '»',
            '…',
        ])
}

/// Without the line it points at: `:12`, `:12:3`, `:12-20`, `#L12`, `#L12-L20`, `(12,3)`.
fn without_line(text: &str) -> &str {
    if let Some((path, fragment)) = text.rsplit_once('#')
        && fragment.starts_with('L')
        && fragment[1..].starts_with(|c: char| c.is_ascii_digit())
        && fragment
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, 'L' | 'C' | '-'))
    {
        return path;
    }
    if let Some((path, position)) = text
        .strip_suffix(')')
        .and_then(|text| text.rsplit_once('('))
        && is_position(position, &[','])
    {
        return path;
    }
    let mut path = text;
    // The line, then the column.
    for _ in 0..2 {
        match path.rsplit_once(':') {
            Some((before, position)) if is_position(position, &['-']) => path = before,
            _ => break,
        }
    }
    path
}

/// Digits, joined by `separators`.
fn is_position(text: &str, separators: &[char]) -> bool {
    text.starts_with(|c: char| c.is_ascii_digit())
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || separators.contains(&c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_spelled_as_written_then_without_what_is_around_it() {
        assert_eq!(spellings("/tmp/a.png"), ["/tmp/a.png"]);
        assert_eq!(spellings("/tmp/a.png."), ["/tmp/a.png.", "/tmp/a.png"]);
        assert_eq!(spellings("'/tmp/my shot.png'"), ["/tmp/my shot.png"]);
        assert_eq!(spellings("(/tmp/a.png)."), ["(/tmp/a.png).", "/tmp/a.png"]);
        assert!(spellings("  ").is_empty());
    }

    #[test]
    fn the_line_it_points_at_is_left_out() {
        for text in [
            "a.md:12",
            "a.md:12:3",
            "a.md:12-20",
            "a.md#L12",
            "a.md#L12-L20",
            "a.md(12,3)",
            "a.md:12.",
        ] {
            assert_eq!(
                spellings(text).last().map(String::as_str),
                Some("a.md"),
                "{text}"
            );
        }
        assert_eq!(spellings("notes#today.md"), ["notes#today.md"]);
    }

    #[test]
    fn a_file_address_is_its_path_and_no_other_address_is_one() {
        assert_eq!(spellings("file:///tmp/my%20shot.png"), ["/tmp/my shot.png"]);
        assert_eq!(spellings("file://localhost/tmp/a.png#x"), ["/tmp/a.png"]);
        assert_eq!(spellings("file:///C:/a.png"), ["C:/a.png"]);
        for elsewhere in ["file://host/a.png", "https://x.dev/a.png", "ssh://h/a.md"] {
            assert!(spellings(elsewhere).is_empty(), "{elsewhere}");
        }
    }

    #[test]
    fn only_whole_escapes_are_decoded() {
        assert_eq!(percent_decoded("a%20b.md").as_deref(), Some("a b.md"));
        assert_eq!(percent_decoded("%C3%A1.md").as_deref(), Some("á.md"));
        assert_eq!(percent_decoded("100%.md"), None);
        assert_eq!(percent_decoded("%F.md"), None);
        assert_eq!(percent_decoded("%FF.md"), None, "not text");
        assert_eq!(percent_decoded("a.md"), None);
    }
}
