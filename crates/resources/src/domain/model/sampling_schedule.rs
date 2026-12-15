use std::time::Duration;

use shared::Timestamp;

use crate::domain::types::sample_detail::SampleDetail;

/// When to sample, from who watches: the popover (`Full`, every couple of seconds while it is
/// open) wins over the button's background total (`Totals`, every half minute by default, or
/// never when the setting is off). Nobody watching: no sampling at all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SamplingSchedule {
    totals_every: Option<Duration>,
    full_every: Option<Duration>,
    last: Option<LastSample>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LastSample {
    at: Timestamp,
    detail: SampleDetail,
    measured_cpu: bool,
}

impl SamplingSchedule {
    /// How soon a sample that could not measure CPU (nothing to compare with yet) is followed
    /// by one that can.
    pub const WARM_UP: Duration = Duration::from_secs(1);

    /// Samples at `detail` every `every` from now on (replacing that detail's interval).
    pub fn watch(&mut self, detail: SampleDetail, every: Duration) {
        *self.interval_mut(detail) = Some(every);
    }

    /// Stops sampling at `detail`.
    pub fn unwatch(&mut self, detail: SampleDetail) {
        *self.interval_mut(detail) = None;
    }

    /// Whether anyone watches.
    pub fn is_watched(&self) -> bool {
        self.wanted().is_some()
    }

    /// What is sampled now and how often: `Full` while watched, else `Totals`; `None`: nobody
    /// watches.
    pub fn wanted(&self) -> Option<(SampleDetail, Duration)> {
        self.full_every
            .map(|every| (SampleDetail::Full, every))
            .or_else(|| self.totals_every.map(|every| (SampleDetail::Totals, every)))
    }

    /// How long until the next sample is due (`ZERO`: now); `None` while nobody watches. A
    /// detail that was not the last sample's is due at once (the popover opening samples
    /// immediately), and so is the first sample; one that could not measure CPU is followed
    /// within `WARM_UP`.
    pub fn due_in(&self, now: Timestamp) -> Option<Duration> {
        let (detail, every) = self.wanted()?;
        let Some(last) = self.last.filter(|last| last.detail == detail) else {
            return Some(Duration::ZERO);
        };
        let every = if last.measured_cpu {
            every
        } else {
            every.min(Self::WARM_UP)
        };
        let elapsed = u64::try_from(now.as_millis().saturating_sub(last.at.as_millis()))
            .map_or(Duration::ZERO, Duration::from_millis);
        Some(every.saturating_sub(elapsed))
    }

    /// Records a sample taken at `at`.
    pub fn sampled(&mut self, detail: SampleDetail, at: Timestamp, measured_cpu: bool) {
        self.last = Some(LastSample {
            at,
            detail,
            measured_cpu,
        });
    }

    fn interval_mut(&mut self, detail: SampleDetail) -> &mut Option<Duration> {
        match detail {
            SampleDetail::Totals => &mut self.totals_every,
            SampleDetail::Full => &mut self.full_every,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: Duration = Duration::from_secs(1);

    fn at(millis: i64) -> Timestamp {
        Timestamp::from_millis(millis)
    }

    fn background() -> SamplingSchedule {
        let mut schedule = SamplingSchedule::default();
        schedule.watch(SampleDetail::Totals, 30 * SECOND);
        schedule
    }

    #[test]
    fn nobody_watching_means_no_sampling() {
        let schedule = SamplingSchedule::default();

        assert_eq!(schedule.due_in(at(0)), None);
        assert_eq!(schedule.wanted(), None);
        assert!(!schedule.is_watched());
    }

    #[test]
    fn the_first_sample_is_due_at_once() {
        assert_eq!(background().due_in(at(0)), Some(Duration::ZERO));
    }

    #[test]
    fn the_next_one_comes_after_the_interval() {
        let mut schedule = background();
        schedule.sampled(SampleDetail::Totals, at(0), true);

        assert_eq!(schedule.due_in(at(10_000)), Some(20 * SECOND));
        assert_eq!(schedule.due_in(at(30_000)), Some(Duration::ZERO));
        assert_eq!(schedule.due_in(at(45_000)), Some(Duration::ZERO));
    }

    #[test]
    fn one_without_cpu_is_followed_within_the_warm_up() {
        let mut schedule = background();
        schedule.sampled(SampleDetail::Totals, at(0), false);

        assert_eq!(schedule.due_in(at(400)), Some(Duration::from_millis(600)));
    }

    #[test]
    fn the_popover_wins_over_the_background_total_and_samples_at_once() {
        let mut schedule = background();
        schedule.sampled(SampleDetail::Totals, at(0), true);

        schedule.watch(SampleDetail::Full, 2 * SECOND);

        assert_eq!(schedule.wanted(), Some((SampleDetail::Full, 2 * SECOND)));
        assert_eq!(schedule.due_in(at(100)), Some(Duration::ZERO));
        schedule.sampled(SampleDetail::Full, at(100), true);
        assert_eq!(schedule.due_in(at(1_100)), Some(SECOND));
    }

    #[test]
    fn closing_the_popover_goes_back_to_the_background_total() {
        let mut schedule = background();
        schedule.watch(SampleDetail::Full, 2 * SECOND);
        schedule.sampled(SampleDetail::Full, at(0), true);

        schedule.unwatch(SampleDetail::Full);

        assert_eq!(schedule.wanted(), Some((SampleDetail::Totals, 30 * SECOND)));
        assert_eq!(schedule.due_in(at(500)), Some(Duration::ZERO));
    }

    #[test]
    fn with_the_background_total_off_only_the_popover_samples() {
        let mut schedule = SamplingSchedule::default();
        schedule.watch(SampleDetail::Full, 2 * SECOND);
        schedule.sampled(SampleDetail::Full, at(0), true);

        schedule.unwatch(SampleDetail::Full);

        assert!(!schedule.is_watched());
        assert_eq!(schedule.due_in(at(5_000)), None);
    }

    #[test]
    fn watching_again_replaces_the_interval() {
        let mut schedule = background();
        schedule.sampled(SampleDetail::Totals, at(0), true);

        schedule.watch(SampleDetail::Totals, 10 * SECOND);

        assert_eq!(schedule.due_in(at(4_000)), Some(6 * SECOND));
    }
}
