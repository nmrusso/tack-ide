/// Text written to a CLI as one bracketed paste (`ESC[200~` … `ESC[201~`): a multi-line message
/// arrives whole instead of submitting at its first line break, as Claude Code and Codex both
/// read it. `SUBMIT` (a carriage return) sent after it submits it.
///
/// The text is cleaned so it cannot leave the paste or drive the terminal: escape and other
/// control characters are dropped (line breaks and tabs kept; `\r\n` and `\r` become `\n`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PastedText(String);

impl PastedText {
    /// Starts a bracketed paste.
    pub const START: &'static str = "\u{1b}[200~";
    /// Ends a bracketed paste.
    pub const END: &'static str = "\u{1b}[201~";
    /// The key that submits what was typed (Enter).
    pub const SUBMIT: &'static str = "\r";

    pub fn new(text: &str) -> Self {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        Self(
            text.chars()
                .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
                .collect(),
        )
    }

    /// The cleaned text.
    pub fn text(&self) -> &str {
        &self.0
    }

    /// Nothing is left to paste once cleaned.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// What is written to the terminal: the text between the paste markers.
    pub fn bracketed(&self) -> String {
        format!("{}{}{}", Self::START, self.0, Self::END)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_the_text_in_bracketed_paste_markers() {
        assert_eq!(
            PastedText::new("line one\nline two").bracketed(),
            "\u{1b}[200~line one\nline two\u{1b}[201~"
        );
        assert_eq!(PastedText::SUBMIT, "\r");
    }

    #[test]
    fn a_paste_end_inside_the_text_cannot_end_the_paste_early() {
        let pasted = PastedText::new("a\u{1b}[201~\rrm -rf /\r");

        assert_eq!(pasted.text(), "a[201~\nrm -rf /\n");
        assert_eq!(pasted.bracketed().matches(PastedText::END).count(), 1);
    }

    #[test]
    fn knows_when_nothing_is_left_to_paste() {
        assert!(!PastedText::new("\r\u{1b}").is_empty());
        assert!(PastedText::new("\u{1b}\u{7}").is_empty());
        assert!(PastedText::new("").is_empty());
    }

    #[test]
    fn keeps_line_breaks_and_tabs_and_drops_other_controls() {
        assert_eq!(
            PastedText::new("a\r\nb\tc\u{7}\u{0}d\u{9b}e").text(),
            "a\nb\tcde"
        );
    }
}
