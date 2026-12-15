/// Suspend every open session of a project (the project was closed): their CLIs stop, and they
/// are offered for restore when the user comes back. Not exposed to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuspendProjectSessionsCommand {
    pub project_id: String,
}
