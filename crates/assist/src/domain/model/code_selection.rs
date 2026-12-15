use crate::domain::types::assist_error::AssistError;

/// The selected code: its lines (1-based, inclusive) and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeSelection {
    pub start_line: u32,
    pub end_line: u32,
    pub text: String,
}

impl CodeSelection {
    /// The largest selection sent to the agent, in bytes.
    pub const MAX_BYTES: usize = 256 * 1024;

    pub fn validated(self) -> Result<Self, AssistError> {
        if self.start_line == 0 || self.end_line < self.start_line {
            return Err(AssistError::invalid_input(
                "target",
                "the selection's lines must be 1-based and end at or after its start",
            ));
        }
        if self.text.len() > Self::MAX_BYTES {
            return Err(AssistError::invalid_input(
                "target",
                format!(
                    "the selection must be at most {} KiB",
                    Self::MAX_BYTES / 1024
                ),
            ));
        }
        Ok(self)
    }

    /// `"line 4"` or `"lines 4-9"`.
    pub fn lines_label(&self) -> String {
        if self.start_line == self.end_line {
            format!("line {}", self.start_line)
        } else {
            format!("lines {}-{}", self.start_line, self.end_line)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn selection(start_line: u32, end_line: u32) -> CodeSelection {
        CodeSelection {
            start_line,
            end_line,
            text: "x".to_owned(),
        }
    }

    #[test]
    fn lines_are_one_based_and_ordered() {
        assert!(selection(1, 1).validated().is_ok());
        assert!(selection(3, 9).validated().is_ok());
        assert!(selection(0, 2).validated().is_err());
        assert!(selection(5, 4).validated().is_err());
    }

    #[test]
    fn a_selection_has_a_size_limit() {
        let big = CodeSelection {
            text: "a".repeat(CodeSelection::MAX_BYTES + 1),
            ..selection(1, 1)
        };
        assert!(big.validated().is_err());
    }

    #[test]
    fn its_label_names_one_line_or_a_range() {
        assert_eq!(selection(4, 4).lines_label(), "line 4");
        assert_eq!(selection(4, 9).lines_label(), "lines 4-9");
    }
}
