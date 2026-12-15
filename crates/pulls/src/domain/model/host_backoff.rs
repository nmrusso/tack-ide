use std::time::Duration;

use shared::Timestamp;

/// How long the host is left alone after it refused for too many requests: one minute, doubled
/// on every refusal in a row up to fifteen, forgotten on the first answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostBackoff {
    until: Option<Timestamp>,
    next: Duration,
}

impl HostBackoff {
    pub const FIRST: Duration = Duration::from_secs(60);
    pub const LONGEST: Duration = Duration::from_secs(15 * 60);

    /// Whether the host must not be asked at `now`.
    pub fn is_active(&self, now: Timestamp) -> bool {
        self.until.is_some_and(|until| now < until)
    }

    /// The host refused at `now`: leave it alone for a while, longer each time in a row.
    pub fn refused(&mut self, now: Timestamp) {
        self.until = Some(after(now, self.next));
        self.next = (self.next * 2).min(Self::LONGEST);
    }

    /// The host answered: no waiting any more.
    pub fn answered(&mut self) {
        *self = Self::default();
    }
}

impl Default for HostBackoff {
    fn default() -> Self {
        Self {
            until: None,
            next: Self::FIRST,
        }
    }
}

/// `at` plus `delay`.
pub(crate) fn after(at: Timestamp, delay: Duration) -> Timestamp {
    let delay = i64::try_from(delay.as_millis()).unwrap_or(i64::MAX);
    Timestamp::from_millis(at.as_millis().saturating_add(delay))
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: Timestamp = Timestamp::from_millis(1_000_000);

    #[test]
    fn a_refusal_leaves_the_host_alone_for_a_minute() {
        let mut backoff = HostBackoff::default();
        assert!(!backoff.is_active(START));
        backoff.refused(START);
        assert!(backoff.is_active(after(START, Duration::from_secs(59))));
        assert!(!backoff.is_active(after(START, Duration::from_secs(60))));
    }

    #[test]
    fn refusals_in_a_row_double_the_wait_up_to_fifteen_minutes() {
        let mut backoff = HostBackoff::default();
        let mut waits = Vec::new();
        for _ in 0..6 {
            waits.push(backoff.next.as_secs());
            backoff.refused(START);
        }
        assert_eq!(waits, [60, 120, 240, 480, 900, 900]);
    }

    #[test]
    fn an_answer_forgets_the_refusals() {
        let mut backoff = HostBackoff::default();
        backoff.refused(START);
        backoff.refused(START);
        backoff.answered();
        assert!(!backoff.is_active(START));
        assert_eq!(backoff, HostBackoff::default());
    }
}
