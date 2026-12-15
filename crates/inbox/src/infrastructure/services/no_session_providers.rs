use providers::ProviderKind;
use shared::SessionId;

use crate::application::ports::session_providers::SessionProviders;

/// `SessionProviders` without the Session module: no session is known (test default; feature
/// `test-support`, never in the app).
pub(crate) struct NoSessionProviders;

impl SessionProviders for NoSessionProviders {
    fn provider_of(&self, _session_id: SessionId) -> Option<ProviderKind> {
        None
    }
}
