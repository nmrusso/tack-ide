use crate::domain::types::claude_hook_event::ClaudeHookEvent;
use crate::domain::types::codex_notify_event::CodexNotifyEvent;
use crate::domain::types::hook_request_id::HookRequestId;
use crate::domain::types::hook_wait_end::HookWaitEnd;

/// An activity signal from a provider CLI, typed per provider: Claude reports through hooks,
/// Codex through its `notify` program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderActivity {
    Claude(ClaudeHookEvent),
    Codex(CodexNotifyEvent),
    /// A hook that waited for the app's decision (`ClaudePermissionRequest::awaiting`) ended
    /// without one. A hook the app answered or released does not report this.
    HookRequestClosed {
        request: HookRequestId,
        end: HookWaitEnd,
    },
}
