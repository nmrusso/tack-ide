//! `ProjectTrustChanged` (or events lost) → `StopUntrustedLanguageServers`.

use projects::ProjectTrustChanged;
use shared::{EventSubscription, SharedError, Subscriber};

use crate::application::commands::stop_untrusted_language_servers_command::StopUntrustedLanguageServersCommand;
use crate::application::handlers::stop_untrusted_language_servers_handler::StopUntrustedLanguageServersHandler;

/// Runs on the blocking pool until the bus closes, on the current async runtime
/// (`NoAsyncRuntime` outside one).
pub(crate) fn start(
    trust_changed: EventSubscription<ProjectTrustChanged>,
    handler: StopUntrustedLanguageServersHandler,
) -> Result<Subscriber, SharedError> {
    let on_lag = handler.clone();
    trust_changed.spawn_subscriber_with_lag(
        "language: on ProjectTrustChanged",
        move |_| stop_untrusted(&handler),
        move |_| stop_untrusted(&on_lag),
    )
}

fn stop_untrusted(handler: &StopUntrustedLanguageServersHandler) {
    handler.handle(StopUntrustedLanguageServersCommand);
}
