//! `ProjectClosed` (or events lost) → `StopUntrustedLanguageServers`. A closed project no longer decides about the worktrees of its repository.

use projects::ProjectClosed;
use shared::{EventSubscription, SharedError, Subscriber};

use crate::application::commands::stop_untrusted_language_servers_command::StopUntrustedLanguageServersCommand;
use crate::application::handlers::stop_untrusted_language_servers_handler::StopUntrustedLanguageServersHandler;

/// Runs on the blocking pool until the bus closes, on the current async runtime
/// (`NoAsyncRuntime` outside one).
pub(crate) fn start(
    closed: EventSubscription<ProjectClosed>,
    handler: StopUntrustedLanguageServersHandler,
) -> Result<Subscriber, SharedError> {
    let on_lag = handler.clone();
    closed.spawn_subscriber_with_lag(
        "language: on ProjectClosed",
        move |_| stop_untrusted(&handler),
        move |_| stop_untrusted(&on_lag),
    )
}

fn stop_untrusted(handler: &StopUntrustedLanguageServersHandler) {
    handler.handle(StopUntrustedLanguageServersCommand);
}
