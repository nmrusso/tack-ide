use providers::HookStamp;
use shared::Timestamp;

/// Where a report of a session's CLI falls in time: when its hook fired (`seq` breaks ties within
/// a millisecond), or when the app received it for a hook that does not say. A report earlier
/// than the last one applied to its session is stale (frames arrive out of order), unless the
/// clock stepped back: the rule is the Provider module's, `HookStamp::is_stale_after`, so a
/// session and its subagents judge a report the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReportOrder {
    pub at: Timestamp,
    pub seq: u32,
}

impl ReportOrder {
    /// Whether a report at `self` is stale once one at `last` was applied
    /// (`HookStamp::is_stale_after`).
    pub fn is_stale_after(self, last: Self) -> bool {
        self.stamp().is_stale_after(last.stamp())
    }

    /// The order of what happened at `at` in the app (a launch, a report without a stamp).
    pub fn at(at: Timestamp) -> Self {
        Self { at, seq: 0 }
    }

    fn stamp(self) -> HookStamp {
        HookStamp {
            fired_at: self.at,
            seq: self.seq,
        }
    }
}
