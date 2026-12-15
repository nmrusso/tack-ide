/// Lines added and removed in a file (`+n −m`). Binary files have none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LineCounts {
    pub added: u32,
    pub removed: u32,
}

impl LineCounts {
    pub fn new(added: u32, removed: u32) -> Self {
        Self { added, removed }
    }

    /// A whole text added (`removed` = 0): one per line, the last one counted even without a
    /// trailing newline.
    pub fn of_added_text(text: &str) -> Self {
        Self::new(line_count(text), 0)
    }

    /// A whole text removed.
    pub fn of_removed_text(text: &str) -> Self {
        Self::new(0, line_count(text))
    }
}

fn line_count(text: &str) -> u32 {
    let newlines = text.bytes().filter(|byte| *byte == b'\n').count();
    let unterminated = usize::from(!text.is_empty() && !text.ends_with('\n'));
    u32::try_from(newlines + unterminated).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_lines_with_and_without_a_trailing_newline() {
        assert_eq!(LineCounts::of_added_text(""), LineCounts::new(0, 0));
        assert_eq!(LineCounts::of_added_text("a\nb\n"), LineCounts::new(2, 0));
        assert_eq!(LineCounts::of_added_text("a\nb"), LineCounts::new(2, 0));
        assert_eq!(LineCounts::of_removed_text("one"), LineCounts::new(0, 1));
    }
}
