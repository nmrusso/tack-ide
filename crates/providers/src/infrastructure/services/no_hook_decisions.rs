use crate::domain::services::hook_decisions::HookDecisions;
use crate::domain::types::hook_decision_error::HookDecisionError;
use crate::domain::types::hook_request_id::HookRequestId;
use crate::domain::types::permission_decision::PermissionDecision;

/// `HookDecisions` when the app has no hook listener: no hook ever waits on it.
pub(crate) struct NoHookDecisions;

impl HookDecisions for NoHookDecisions {
    fn send(
        &self,
        request: &HookRequestId,
        _decision: Option<&PermissionDecision>,
    ) -> Result<(), HookDecisionError> {
        Err(HookDecisionError::Gone(request.clone()))
    }
}
