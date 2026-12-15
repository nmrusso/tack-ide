use crate::domain::types::task_state::TaskState;

/// One checkbox item of a task list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    text: String,
    state: TaskState,
    depth: usize,
    line: usize,
}

impl Task {
    pub(crate) fn new(
        text: impl Into<String>,
        state: TaskState,
        depth: usize,
        line: usize,
    ) -> Self {
        Self {
            text: text.into(),
            state,
            depth,
            line,
        }
    }

    /// The item's text after the marker, trimmed.
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn state(&self) -> TaskState {
        self.state
    }

    /// Nesting among task items: 0 for a top-level task, 1 for a task nested under it…
    pub fn depth(&self) -> usize {
        self.depth
    }

    /// 1-based line in the document.
    pub fn line(&self) -> usize {
        self.line
    }

    pub fn is_done(&self) -> bool {
        self.state == TaskState::Done
    }

    pub fn is_in_progress(&self) -> bool {
        self.state == TaskState::InProgress
    }

    pub fn is_blocked(&self) -> bool {
        self.state == TaskState::Blocked
    }
}
