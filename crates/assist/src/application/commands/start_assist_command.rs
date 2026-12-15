use providers::ProviderKindView;
use serde::Deserialize;

use crate::application::mappers::assist_follow_up_view::AssistFollowUpView;
use crate::application::mappers::assist_mode_view::AssistModeView;
use crate::application::mappers::assist_target_view::AssistTargetView;

/// Ask the code assistant to change (`edit`) or explain (`ask`) code of a file open in the
/// editor. It runs read-only in `root` (the file's worktree root, an open project's or a
/// session's folder), on `provider` (else Settings → Assistant's) with `model` (else the one
/// configured for that provider). Progress and the result arrive as `assist-progress`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StartAssistCommand {
    pub mode: AssistModeView,
    /// Absolute path of the worktree root: the agent's working directory.
    pub root: String,
    /// The file: absolute, or relative to the root.
    pub file_path: String,
    /// The editor's language id (`rust`, `typescript`…).
    #[serde(default)]
    #[specta(optional)]
    pub language: Option<String>,
    pub target: AssistTargetView,
    /// The code before the target (a few dozen lines).
    #[serde(default)]
    #[specta(optional)]
    pub context_before: String,
    /// The code after the target.
    #[serde(default)]
    #[specta(optional)]
    pub context_after: String,
    pub instruction: String,
    /// Files mentioned with `@path` (relative to the root; the `@` may be kept).
    #[serde(default)]
    #[specta(optional)]
    pub mentions: Vec<String>,
    /// A retry with a follow-up: the attempt it refines.
    #[serde(default)]
    #[specta(optional)]
    pub follow_up: Option<AssistFollowUpView>,
    /// Overrides Settings → Assistant's provider for this request.
    #[serde(default)]
    #[specta(optional)]
    pub provider: Option<ProviderKindView>,
    /// Overrides the configured model for this request (`""`: the configured one).
    #[serde(default)]
    #[specta(optional)]
    pub model: Option<String>,
}
