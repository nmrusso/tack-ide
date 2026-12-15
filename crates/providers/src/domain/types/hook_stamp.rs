use shared::Timestamp;

/// When a hook fired, as `tack-hook` read its clock on start: wall-clock milliseconds, then
/// the nanoseconds within that millisecond (`seq`) to break ties. Orders a session's reports by
/// when they happened, whatever order their frames arrived in.
///
/// A report fired before the last one applied is stale (frames arrive out of order), unless it
/// is earlier by more than `CLOCK_STEP_TOLERANCE_MS`: then the wall clock was set back (NTP, a
/// manual change) and the report is taken as the newest, so a step back never silences anyone
/// who follows these reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HookStamp {
    pub fired_at: Timestamp,
    pub seq: u32,
}

impl HookStamp {
    /// How much earlier than the last report one may be and still be stale (out of order);
    /// beyond it the clock stepped back. Hooks give up within seconds, so a real out-of-order
    /// frame is never that late.
    pub const CLOCK_STEP_TOLERANCE_MS: i64 = 60_000;

    /// Whether a report fired at `self` is stale once one fired at `last` was applied: earlier,
    /// but by no more than `CLOCK_STEP_TOLERANCE_MS`.
    pub fn is_stale_after(self, last: Self) -> bool {
        self < last
            && last
                .fired_at
                .as_millis()
                .saturating_sub(self.fired_at.as_millis())
                <= Self::CLOCK_STEP_TOLERANCE_MS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fired(millis: i64, seq: u32) -> HookStamp {
        HookStamp {
            fired_at: Timestamp::from_millis(millis),
            seq,
        }
    }

    #[test]
    fn an_earlier_stamp_within_the_tolerance_is_stale() {
        let last = fired(100_000, 5);

        assert!(fired(100_000, 4).is_stale_after(last));
        assert!(fired(100_000 - HookStamp::CLOCK_STEP_TOLERANCE_MS, 0).is_stale_after(last));
    }

    #[test]
    fn the_same_or_a_later_stamp_is_not_stale() {
        let last = fired(100_000, 5);

        assert!(!fired(100_000, 5).is_stale_after(last));
        assert!(!fired(100_000, 6).is_stale_after(last));
        assert!(!fired(100_001, 0).is_stale_after(last));
    }

    #[test]
    fn a_stamp_earlier_than_the_tolerance_is_a_clock_step_back_not_stale() {
        let last = fired(100_000, 5);

        assert!(!fired(100_000 - HookStamp::CLOCK_STEP_TOLERANCE_MS - 1, 9).is_stale_after(last));
    }
}
