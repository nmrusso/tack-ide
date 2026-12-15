use std::sync::Arc;
use std::thread;

use crate::application::mappers::provider_view::ProviderView;
use crate::application::queries::list_providers_query::ListProvidersQuery;
use crate::domain::model::provider::Provider;
use crate::domain::services::binary_locator::BinaryLocator;
use crate::domain::types::provider_kind::ProviderKind;

/// Detects every provider: looks its binary up on `PATH` and asks it `--version`.
///
/// Blocking (starts one process per installed provider, each bounded by the locator's timeout;
/// they run in parallel): async entry points run it on a blocking thread, which is why it is
/// `Clone`.
#[derive(Clone)]
pub struct ListProvidersHandler {
    locator: Arc<dyn BinaryLocator>,
}

impl ListProvidersHandler {
    pub(crate) fn new(locator: Arc<dyn BinaryLocator>) -> Self {
        Self { locator }
    }

    pub fn handle(&self, _query: ListProvidersQuery) -> Vec<ProviderView> {
        thread::scope(|scope| {
            #[expect(
                clippy::needless_collect,
                reason = "spawn every probe before joining any, so they run in parallel"
            )]
            let probes: Vec<_> = ProviderKind::ALL
                .into_iter()
                .map(|kind| (kind, scope.spawn(move || self.detect(kind))))
                .collect();
            probes
                .into_iter()
                .map(|(kind, probe)| {
                    probe
                        .join()
                        .unwrap_or_else(|_| Provider::not_installed(kind))
                })
                .map(|provider| ProviderView::from(&provider))
                .collect()
        })
    }

    fn detect(&self, kind: ProviderKind) -> Provider {
        let Some(binary) = self.locator.locate(kind.binary_name()) else {
            tracing::info!(provider = %kind, "provider not found on PATH");
            return Provider::not_installed(kind);
        };
        match self.locator.version(&binary) {
            Ok(version) => {
                tracing::info!(provider = %kind, binary = %binary.display(), %version, "provider detected");
                Provider::detected(kind, binary, version)
            }
            Err(error) => {
                tracing::warn!(provider = %kind, binary = %binary.display(), error = %shared::error_chain(&error), "provider unavailable");
                Provider::unresponsive(kind, binary)
            }
        }
    }
}
