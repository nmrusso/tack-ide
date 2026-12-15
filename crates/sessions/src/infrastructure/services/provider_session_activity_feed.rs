use std::sync::Arc;

use providers::ActivitySource;
use shared::{BroadcastEventBus, EventBus, EventSubscription};

use crate::application::ports::session_activity_feed::SessionActivityFeed;
use crate::domain::types::activity_feed_item::ActivityFeedItem;
use crate::infrastructure::mappers::provider_activity_mapper;

/// `SessionActivityFeed` on the Provider module's contract: each `ActivityReported` of its
/// `ActivitySource`, mapped to the session's terms (`provider_activity_mapper`) and forwarded in
/// order, off the async workers.
pub(crate) struct ProviderSessionActivityFeed {
    source: Arc<dyn ActivitySource>,
}

impl ProviderSessionActivityFeed {
    /// As large as the app's activity bus: bursts of hooks (parallel subagents) fit.
    pub(crate) const CAPACITY: usize = 4096;

    pub(crate) fn new(source: Arc<dyn ActivitySource>) -> Self {
        Self { source }
    }
}

impl SessionActivityFeed for ProviderSessionActivityFeed {
    /// Call inside the app's async runtime: the forwarding runs on its blocking pool. Without
    /// one, nothing is forwarded and the returned subscription closes at once (logged).
    fn subscribe(&self) -> EventSubscription<ActivityFeedItem> {
        let mapped = Arc::new(BroadcastEventBus::<ActivityFeedItem>::new(Self::CAPACITY));
        let subscription = mapped.subscribe();
        let lost = mapped.clone();
        // Ends when the source closes; dropping `mapped` then closes the subscription.
        let forwarding = self.source.subscribe().spawn_subscriber_with_lag(
            "sessions.activity-feed",
            move |activity| match provider_activity_mapper::to_session(&activity) {
                Some(report) => {
                    mapped.publish(ActivityFeedItem::Reported(report));
                }
                None => tracing::debug!(
                    session_id = %activity.session_id,
                    "activity of something that is not a session ignored"
                ),
            },
            move |skipped| {
                tracing::warn!(skipped, "activity lost before reaching sessions");
                lost.publish(ActivityFeedItem::Lost { skipped });
            },
        );
        if let Err(error) = forwarding {
            tracing::error!(%error, "session activity not followed");
        }
        subscription
    }
}
