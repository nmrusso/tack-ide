//! `ActivityReported` → `RecordAgentActivity`. Reports lost (this subscriber fell behind) →
//! `DetectStalledAgents` at once: every running subagent is checked against its transcript
//! instead of waiting for hooks that will not come.

use providers::ActivityReported;
use shared::{EventSubscription, SharedError, Subscriber};

use crate::application::commands::detect_stalled_agents_command::DetectStalledAgentsCommand;
use crate::application::commands::record_agent_activity_command::RecordAgentActivityCommand;
use crate::application::handlers::detect_stalled_agents_handler::DetectStalledAgentsHandler;
use crate::application::handlers::record_agent_activity_handler::RecordAgentActivityHandler;

/// Runs until the bus closes.
pub(crate) fn start(
    activity: EventSubscription<ActivityReported>,
    record: RecordAgentActivityHandler,
    review: DetectStalledAgentsHandler,
) -> Result<Subscriber, SharedError> {
    activity.spawn_subscriber_with_lag(
        "agents-on-activity-reported",
        move |reported| record.handle(RecordAgentActivityCommand { activity: reported }),
        move |skipped| {
            tracing::warn!(
                skipped,
                "session activity lost before reaching subagents; reviewing them"
            );
            review.handle(DetectStalledAgentsCommand);
        },
    )
}
