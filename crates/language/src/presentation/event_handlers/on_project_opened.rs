//! `ProjectOpened` (or events lost) → `StopUntrustedLanguageServers`. A project opened inside a trusted one decides about its own folder from then on, and a new one is
//! not trusted.

use projects::ProjectOpened;
use shared::{EventSubscription, SharedError, Subscriber};

use crate::application::commands::stop_untrusted_language_servers_command::StopUntrustedLanguageServersCommand;
use crate::application::handlers::stop_untrusted_language_servers_handler::StopUntrustedLanguageServersHandler;

/// Runs on the blocking pool until the bus closes, on the current async runtime
/// (`NoAsyncRuntime` outside one).
pub(crate) fn start(
    opened: EventSubscription<ProjectOpened>,
    handler: StopUntrustedLanguageServersHandler,
) -> Result<Subscriber, SharedError> {
    let on_lag = handler.clone();
    opened.spawn_subscriber_with_lag(
        "language: on ProjectOpened",
        move |_| stop_untrusted(&handler),
        move |_| stop_untrusted(&on_lag),
    )
}

fn stop_untrusted(handler: &StopUntrustedLanguageServersHandler) {
    handler.handle(StopUntrustedLanguageServersCommand);
}
