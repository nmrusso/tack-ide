use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// A point in time: milliseconds since the Unix epoch (UTC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(i64);

impl Timestamp {
    pub const fn from_millis(millis: i64) -> Self {
        Self(millis)
    }

    pub const fn as_millis(self) -> i64 {
        self.0
    }

    /// The wall-clock time `at` (a file's modification time, say), to the millisecond. Before the
    /// epoch it is negative; beyond what `i64` milliseconds hold it saturates.
    pub fn from_system_time(at: SystemTime) -> Self {
        let millis = match at.duration_since(UNIX_EPOCH) {
            Ok(after) => i64::try_from(after.as_millis()).unwrap_or(i64::MAX),
            Err(before) => {
                i64::try_from(before.duration().as_millis()).map_or(i64::MIN, i64::saturating_neg)
            }
        };
        Self(millis)
    }

    /// How long after `earlier` this is; zero when `earlier` is not earlier.
    pub fn saturating_duration_since(self, earlier: Self) -> Duration {
        let millis = i128::from(self.0) - i128::from(earlier.0);
        Duration::from_millis(u64::try_from(millis.max(0)).unwrap_or(u64::MAX))
    }

    /// The epoch milliseconds as the UI's `number` (a JavaScript `Date` time value). The one
    /// place the integer becomes a float: exact up to 2^53 ms, hundreds of thousands of years.
    pub const fn as_ui_millis(self) -> f64 {
        self.0 as f64
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::*;

    #[test]
    fn the_duration_since_an_earlier_time_is_the_difference() {
        let earlier = Timestamp::from_millis(1_000);
        let later = Timestamp::from_millis(3_500);
        assert_eq!(
            later.saturating_duration_since(earlier),
            Duration::from_millis(2_500)
        );
    }

    #[test]
    fn the_duration_since_a_later_time_saturates_at_zero() {
        let earlier = Timestamp::from_millis(1_000);
        let later = Timestamp::from_millis(3_500);
        assert_eq!(earlier.saturating_duration_since(later), Duration::ZERO);
    }

    #[test]
    fn the_duration_across_the_whole_range_does_not_overflow() {
        let first = Timestamp::from_millis(i64::MIN);
        let last = Timestamp::from_millis(i64::MAX);
        assert_eq!(
            last.saturating_duration_since(first),
            Duration::from_millis(u64::MAX)
        );
    }

    #[test]
    fn a_system_time_converts_to_its_epoch_millis() {
        let at = UNIX_EPOCH + Duration::from_millis(1_704_067_200_123);
        assert_eq!(
            Timestamp::from_system_time(at),
            Timestamp::from_millis(1_704_067_200_123)
        );
    }

    #[test]
    fn a_system_time_before_the_epoch_is_negative() {
        let Some(at) = UNIX_EPOCH.checked_sub(Duration::from_millis(1_500)) else {
            return; // A platform that cannot represent it has nothing to convert.
        };
        assert_eq!(
            Timestamp::from_system_time(at),
            Timestamp::from_millis(-1_500)
        );
    }

    #[test]
    fn a_system_time_beyond_the_range_saturates() {
        let Some(far) = UNIX_EPOCH.checked_add(Duration::from_secs(u64::MAX / 1_000)) else {
            return; // A platform that cannot represent it has nothing to convert.
        };
        assert_eq!(
            Timestamp::from_system_time(far),
            Timestamp::from_millis(i64::MAX)
        );
    }

    #[test]
    fn the_ui_millis_are_the_epoch_millis_as_a_float() {
        assert_eq!(
            Timestamp::from_millis(1_704_067_200_123)
                .as_ui_millis()
                .to_bits(),
            1_704_067_200_123_f64.to_bits()
        );
        assert_eq!(
            Timestamp::from_millis(-7).as_ui_millis().to_bits(),
            (-7_f64).to_bits()
        );
    }
}
