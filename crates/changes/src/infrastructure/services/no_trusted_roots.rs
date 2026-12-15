use std::path::Path;

use shared::TrustedRoots;

/// No folder is trusted: git for callers that need nothing from the trust, and for the trust
/// rules themselves, which must never end up asking for trust.
pub(crate) struct NoTrustedRoots;

impl TrustedRoots for NoTrustedRoots {
    fn trusts(&self, _path: &Path) -> bool {
        false
    }

    fn distrusts(&self, _path: &Path) -> bool {
        false
    }
}
