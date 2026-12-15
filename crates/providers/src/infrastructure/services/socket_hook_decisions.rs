use std::sync::Arc;

use crate::domain::services::hook_decisions::HookDecisions;
use crate::domain::types::hook_decision_error::HookDecisionError;
use crate::domain::types::hook_request_id::HookRequestId;
use crate::domain::types::permission_decision::PermissionDecision;
use crate::infrastructure::mappers::hook_reply_mapper;
use crate::infrastructure::services::hook_reply_registry::HookReplyRegistry;

/// `HookDecisions` over the hook socket: the reply goes on the connection the waiting hook
/// opened (`HookReplyRegistry`), which then closes.
pub(crate) struct SocketHookDecisions {
    waiting: Arc<HookReplyRegistry>,
}

impl SocketHookDecisions {
    pub(crate) fn new(waiting: Arc<HookReplyRegistry>) -> Self {
        Self { waiting }
    }
}

impl HookDecisions for SocketHookDecisions {
    fn send(
        &self,
        request: &HookRequestId,
        decision: Option<&PermissionDecision>,
    ) -> Result<(), HookDecisionError> {
        let stream = self
            .waiting
            .take(request)
            .ok_or_else(|| HookDecisionError::Gone(request.clone()))?;
        HookReplyRegistry::reply(stream, &hook_reply_mapper::to_body(request, decision)).map_err(
            |cause| HookDecisionError::Undelivered {
                request: request.clone(),
                cause,
            },
        )
    }
}
