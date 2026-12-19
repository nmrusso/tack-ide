//! What a terminal printed, as the text a reader sees.

/// `text` without its CSI (`ESC [ … final`), OSC (`ESC ] … BEL` or `ESC ] … ESC \`) and
/// two-character escape sequences.
pub fn without_escape_sequences(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        if character != '\u{1b}' {
            plain.push(character);
            continue;
        }
        match chars.next() {
            Some('[') => {
                for parameter in chars.by_ref() {
                    if ('\u{40}'..='\u{7e}').contains(&parameter) {
                        break;
                    }
                }
            }
            Some(']') => {
                while let Some(parameter) = chars.next() {
                    if parameter == '\u{7}' {
                        break;
                    }
                    if parameter == '\u{1b}' && chars.peek() == Some(&'\\') {
                        chars.next();
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    plain
}

#[cfg(test)]
mod tests {
    use super::without_escape_sequences;

    #[test]
    fn escape_sequences_are_removed_and_the_text_kept() {
        assert_eq!(
            without_escape_sequences(
                "\u{1b}[?25l\u{1b}[2J\u{1b}[m\u{1b}[Hcwd=C:\\work\r\n\u{1b}]0;title\u{7}ok\u{1b}=\u{1b}]2;x\u{1b}\\!"
            ),
            "cwd=C:\\work\r\nok!"
        );
    }
}
