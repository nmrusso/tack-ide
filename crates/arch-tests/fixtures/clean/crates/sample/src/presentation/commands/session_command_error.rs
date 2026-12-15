// The file's main type is declared by a macro.
shared::command_error!(
    /// What a sessions command rejects with.
    SessionCommandError,
    SessionErrorKind
);

pub enum SessionErrorKind {
    NotFound,
}
