use std::path::PathBuf;
use std::time::Duration;

use crate::domain::model::assist_cancellation::AssistCancellation;
use crate::domain::types::root_trust::RootTrust;

/// One run of an agent CLI: the prompt, run in `cwd` (the file's worktree root, so its
/// CLAUDE.md / AGENTS.md and skills apply when it `loads_project_context`: never in a root the
/// user does not trust), with `model` (`None`: the CLI's default), stopped past `timeout` or when `cancellation` is cancelled.
#[derive(Debug, Clone)]
pub struct EngineRun {
    pub cwd: PathBuf,
    pub prompt: String,
    pub model: Option<String>,
    pub root_trust: RootTrust,
    pub timeout: Duration,
    pub cancellation: AssistCancellation,
}

impl EngineRun {
    pub fn loads_project_context(&self) -> bool {
        self.root_trust
            == RootTrust::Trusted {
                load_project_context: true,
            }
    }

    pub fn is_in_an_untrusted_root(&self) -> bool {
        self.root_trust == RootTrust::Untrusted
    }
}
