use std::sync::Arc;

use crate::infrastructure::services::operation_step::OperationStep;

/// What a test does at each `OperationStep` (swapping a folder for a symlink, say), so a race
/// with another process is exercised the same way every time. The app's adapters have none.
#[derive(Clone, Default)]
pub(crate) struct StepHook(Option<Arc<dyn Fn(OperationStep) + Send + Sync>>);

impl StepHook {
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn new(hook: impl Fn(OperationStep) + Send + Sync + 'static) -> Self {
        Self(Some(Arc::new(hook)))
    }

    pub(crate) fn reached(&self, step: OperationStep) {
        if let Some(hook) = &self.0 {
            hook(step);
        }
    }
}
