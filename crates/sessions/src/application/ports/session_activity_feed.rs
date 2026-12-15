use shared::EventSubscription;

use crate::domain::types::activity_feed_item::ActivityFeedItem;

/// Port: the activity reported by sessions' CLIs (Claude hooks, Codex `notify`), already in the
/// session's terms. The adapter reads the Provider module's `ActivitySource` and maps each
/// provider signal to a `SessionActivity`.
pub trait SessionActivityFeed: Send + Sync {
    /// The activity reported from now on, in the order it was received, with word of any
    /// reports lost on the way (`ActivityFeedItem::Lost`).
    fn subscribe(&self) -> EventSubscription<ActivityFeedItem>;
}
