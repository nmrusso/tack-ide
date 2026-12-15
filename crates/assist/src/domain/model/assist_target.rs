use crate::domain::model::code_selection::CodeSelection;
use crate::domain::types::assist_error::AssistError;

/// Where in the file the request applies: the selected code, or the cursor (1-based line and
/// column) when nothing is selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssistTarget {
    Selection(CodeSelection),
    Cursor { line: u32, column: u32 },
}

impl AssistTarget {
    pub fn has_selection(&self) -> bool {
        matches!(self, Self::Selection(_))
    }

    pub fn validated(self) -> Result<Self, AssistError> {
        match self {
            Self::Selection(selection) => selection.validated().map(Self::Selection),
            Self::Cursor { line, column } if line == 0 || column == 0 => Err(
                AssistError::invalid_input("target", "the cursor's line and column are 1-based"),
            ),
            cursor @ Self::Cursor { .. } => Ok(cursor),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cursor_is_one_based() {
        assert!(
            AssistTarget::Cursor { line: 1, column: 1 }
                .validated()
                .is_ok()
        );
        assert!(
            AssistTarget::Cursor { line: 0, column: 1 }
                .validated()
                .is_err()
        );
        assert!(
            AssistTarget::Cursor { line: 3, column: 0 }
                .validated()
                .is_err()
        );
    }

    #[test]
    fn only_a_selection_has_a_selection() {
        let selection = AssistTarget::Selection(CodeSelection {
            start_line: 1,
            end_line: 1,
            text: "x".to_owned(),
        });
        assert!(selection.has_selection());
        assert!(!AssistTarget::Cursor { line: 1, column: 1 }.has_selection());
    }
}
