use crate::domain::model::task_syntax::TaskSyntax;

/// How an artifact is read: a document to render, or a task list to parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtifactKind {
    Doc,
    Tasks(TaskSyntax),
}
