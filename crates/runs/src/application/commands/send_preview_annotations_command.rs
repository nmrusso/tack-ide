use serde::Deserialize;

use crate::application::mappers::preview_annotation_view::PreviewAnnotationView;

/// Type annotations into session `sessionId`'s prompt (not submitted): their snapshot paths
/// (Claude Code attaches them as images) and what each marks. For a subagent's context
/// (`subagentId`), the message goes to its parent session and names it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SendPreviewAnnotationsCommand {
    pub session_id: String,
    pub subagent_id: Option<String>,
    /// The worktree the previewed run runs in.
    pub worktree: Option<String>,
    pub annotations: Vec<PreviewAnnotationView>,
    /// An overall note, before the annotations.
    pub note: Option<String>,
}
