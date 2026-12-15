/// What the user asks the assistant for: a change to the code (Edit, the default) or an answer
/// about it (Ask).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AssistMode {
    #[default]
    Edit,
    Ask,
}

impl AssistMode {
    /// The answer is code for the editor buffer (not Markdown for the user to read).
    pub fn is_edit(self) -> bool {
        matches!(self, Self::Edit)
    }
}
