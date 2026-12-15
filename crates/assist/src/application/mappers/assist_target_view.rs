use serde::{Deserialize, Serialize};

use crate::domain::model::assist_target::AssistTarget;
use crate::domain::model::code_selection::CodeSelection;

/// Where the request applies, by `kind`: the selection (1-based lines, inclusive, and its text)
/// or the cursor (1-based line and column) when nothing is selected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AssistTargetView {
    Selection {
        #[serde(rename = "startLine")]
        start_line: u32,
        #[serde(rename = "endLine")]
        end_line: u32,
        text: String,
    },
    Cursor {
        line: u32,
        column: u32,
    },
}

impl From<AssistTargetView> for AssistTarget {
    fn from(target: AssistTargetView) -> Self {
        match target {
            AssistTargetView::Selection {
                start_line,
                end_line,
                text,
            } => Self::Selection(CodeSelection {
                start_line,
                end_line,
                text,
            }),
            AssistTargetView::Cursor { line, column } => Self::Cursor { line, column },
        }
    }
}
