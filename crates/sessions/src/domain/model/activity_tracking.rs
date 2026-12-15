use std::time::Duration;

use shared::Timestamp;

use crate::domain::types::report_order::ReportOrder;

/// What a session has seen of its CLI's activity signals: the reports it applied (Claude hooks,
/// Codex `notify`) and its terminal's output. Not saved: a session read back has seen nothing.
///
/// Rules:
/// - A report earlier than the last one applied is stale (`ReportOrder::is_stale_after`: not
///   when the clock stepped back) and changes nothing.
/// - Applying a report means its CLI reports its activity, until its reports are forgotten
///   (they may have been lost).
/// - A launch starts over: reports of the previous CLI are stale, its output counts from zero.
/// - Its terminal printed when its output count grew; a smaller or equal count changes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ActivityTracking {
    /// Whether its current CLI has reported its activity (hooks, `notify`).
    reports_activity: bool,
    /// When the last applied report was received (its activity's clock).
    last_report_at: Option<Timestamp>,
    /// Where the last applied report falls in time (when its hook fired); earlier reports are
    /// stale. A launch sets it to the launch.
    last_report_order: Option<ReportOrder>,
    /// Its terminal's output count when last observed.
    output_bytes: u64,
    /// When its terminal was last seen printing.
    last_output_at: Option<Timestamp>,
}

impl ActivityTracking {
    /// Nothing reported or printed yet.
    pub(crate) const fn new() -> Self {
        Self {
            reports_activity: false,
            last_report_at: None,
            last_report_order: None,
            output_bytes: 0,
            last_output_at: None,
        }
    }

    /// Its CLI launched at `at`: whatever was reported before is stale and its output counts
    /// from zero; it does not report its activity until its first report.
    pub(crate) fn since_launch(at: Timestamp) -> Self {
        Self {
            last_report_at: Some(at),
            last_report_order: Some(ReportOrder::at(at)),
            ..Self::new()
        }
    }

    /// Whether its CLI reports its activity (a report was applied and not forgotten since).
    pub(crate) const fn reports_activity(&self) -> bool {
        self.reports_activity
    }

    /// Applies a report fired at `order` and received at `at`; `false` (nothing changes) when
    /// it is stale after the last one applied.
    pub(crate) fn accept_report(&mut self, order: ReportOrder, at: Timestamp) -> bool {
        if self
            .last_report_order
            .is_some_and(|last| order.is_stale_after(last))
        {
            return false;
        }
        self.last_report_at = Some(at);
        self.last_report_order = Some(order);
        self.reports_activity = true;
        true
    }

    /// Its CLI's reports may have been lost: it no longer counts on them until the next one.
    /// `false` when it was not counting on them (nothing changes).
    pub(crate) fn forget_reports(&mut self) -> bool {
        if !self.reports_activity {
            return false;
        }
        self.reports_activity = false;
        true
    }

    /// Its terminal's output count (`bytes` printed so far), observed at `at`; `true` when it
    /// printed since last observed.
    pub(crate) fn observe_output(&mut self, bytes: u64, at: Timestamp) -> bool {
        let printed = bytes > self.output_bytes;
        if printed {
            self.output_bytes = bytes;
            self.last_output_at = Some(at);
        }
        printed
    }

    /// Its terminal printed nothing for at least `quiet` before `at` (or never printed).
    pub(crate) fn is_quiet_for(&self, quiet: Duration, at: Timestamp) -> bool {
        self.last_output_at
            .is_none_or(|last| at.saturating_duration_since(last) >= quiet)
    }

    /// A report was applied less than `within` before `at` (a launch counts as one).
    pub(crate) fn reported_within(&self, within: Duration, at: Timestamp) -> bool {
        self.last_report_at
            .is_some_and(|last| at.saturating_duration_since(last) < within)
    }

    /// Its last sign of life: the later of its last output and its last applied report (or
    /// launch); `None` when it has seen neither.
    pub(crate) fn last_sign(&self) -> Option<Timestamp> {
        self.last_output_at.max(self.last_report_at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAUNCH: Timestamp = Timestamp::from_millis(1_700_000_000_000);
    const SECOND: i64 = 1_000;

    fn at(seconds: i64) -> Timestamp {
        Timestamp::from_millis(LAUNCH.as_millis() + seconds * SECOND)
    }

    fn fired(seconds: i64) -> ReportOrder {
        ReportOrder::at(at(seconds))
    }

    fn reporting(seconds: i64) -> ActivityTracking {
        let mut tracking = ActivityTracking::since_launch(LAUNCH);
        assert!(tracking.accept_report(fired(seconds), at(seconds)));
        tracking
    }

    #[test]
    fn a_new_tracking_has_seen_nothing() {
        let tracking = ActivityTracking::new();

        assert!(!tracking.reports_activity());
        assert_eq!(tracking.last_sign(), None);
        assert!(tracking.is_quiet_for(Duration::ZERO, LAUNCH));
        assert!(!tracking.reported_within(Duration::from_secs(3), LAUNCH));
    }

    #[test]
    fn a_launch_counts_as_the_last_report_without_reporting_activity() {
        let tracking = ActivityTracking::since_launch(LAUNCH);

        assert!(!tracking.reports_activity());
        assert_eq!(tracking.last_sign(), Some(LAUNCH));
        assert!(tracking.reported_within(Duration::from_secs(3), at(2)));
        assert!(!tracking.reported_within(Duration::from_secs(3), at(3)));
    }

    #[test]
    fn an_applied_report_means_its_cli_reports_its_activity() {
        let tracking = reporting(5);

        assert!(tracking.reports_activity());
        assert_eq!(tracking.last_sign(), Some(at(5)));
    }

    #[test]
    fn a_report_fired_before_the_launch_is_stale_and_changes_nothing() {
        let mut tracking = ActivityTracking::since_launch(at(10));
        let before = tracking.clone();

        assert!(!tracking.accept_report(fired(9), at(11)));
        assert_eq!(tracking, before);
    }

    #[test]
    fn reports_are_ordered_by_when_they_fired_not_by_arrival() {
        let mut tracking = reporting(5);

        assert!(!tracking.accept_report(fired(4), at(6)));
        assert!(tracking.accept_report(fired(5), at(7)));
        assert_eq!(tracking.last_sign(), Some(at(7)));
    }

    #[test]
    fn a_clock_step_back_is_not_stale() {
        let mut tracking = reporting(120);

        assert!(tracking.accept_report(fired(10), at(121)));
    }

    #[test]
    fn a_new_tracking_accepts_any_report() {
        let mut tracking = ActivityTracking::new();

        assert!(tracking.accept_report(fired(-100), at(1)));
        assert!(tracking.reports_activity());
    }

    #[test]
    fn forgetting_reports_stops_counting_on_them_once() {
        let mut tracking = reporting(5);

        assert!(tracking.forget_reports());
        assert!(!tracking.reports_activity());
        assert!(!tracking.forget_reports());
    }

    #[test]
    fn forgetting_reports_keeps_their_order() {
        let mut tracking = reporting(5);
        tracking.forget_reports();

        assert!(!tracking.accept_report(fired(4), at(6)));
    }

    #[test]
    fn a_growing_output_count_is_printing_and_a_same_or_smaller_one_is_not() {
        let mut tracking = ActivityTracking::since_launch(LAUNCH);

        assert!(tracking.observe_output(10, at(1)));
        assert!(!tracking.observe_output(10, at(2)));
        assert!(!tracking.observe_output(4, at(3)));
        assert!(tracking.observe_output(11, at(4)));
        assert_eq!(tracking.last_sign(), Some(at(4)));
    }

    #[test]
    fn it_is_quiet_once_nothing_printed_for_the_given_spell() {
        let mut tracking = ActivityTracking::since_launch(LAUNCH);
        tracking.observe_output(10, at(1));
        tracking.observe_output(10, at(3));
        let spell = Duration::from_secs(3);

        assert!(!tracking.is_quiet_for(spell, at(3)));
        assert!(tracking.is_quiet_for(spell, at(4)));
    }

    #[test]
    fn its_last_sign_is_the_later_of_its_output_and_its_last_report() {
        let mut tracking = reporting(5);
        tracking.observe_output(1, at(3));

        assert_eq!(tracking.last_sign(), Some(at(5)));

        tracking.observe_output(2, at(8));

        assert_eq!(tracking.last_sign(), Some(at(8)));
    }

    #[test]
    fn a_launch_counts_its_output_from_zero_and_has_not_printed_yet() {
        let mut tracking = ActivityTracking::since_launch(LAUNCH);

        assert!(tracking.is_quiet_for(Duration::ZERO, LAUNCH));
        assert!(tracking.observe_output(1, at(1)));
    }
}
