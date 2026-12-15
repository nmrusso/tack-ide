use std::time::Duration;

use resources::{
    ResourceDetailView, ResourceError, SampleResourceUsageCommand, UnwatchResourceUsageCommand,
    WatchResourceUsageCommand,
};

use crate::fakes::{Fixture, fixture};

pub fn watch(fixture: &Fixture, detail: ResourceDetailView, interval_ms: u32) {
    fixture
        .handlers
        .watch_resource_usage
        .handle(WatchResourceUsageCommand {
            detail,
            interval_ms,
        })
        .expect("watched");
}

pub fn unwatch(fixture: &Fixture, detail: ResourceDetailView) {
    fixture
        .handlers
        .unwatch_resource_usage
        .handle(UnwatchResourceUsageCommand { detail });
}

pub fn tick(fixture: &Fixture) -> Option<Duration> {
    fixture
        .handlers
        .sample_resource_usage
        .handle(SampleResourceUsageCommand {})
}

#[test]
fn nobody_watching_means_nothing_is_sampled() {
    let mut fixture = fixture();

    assert_eq!(tick(&fixture), None);
    assert_eq!(fixture.stats.snapshots(), 0);
    assert!(fixture.published().is_empty());
}

#[test]
fn intervals_out_of_range_are_refused() {
    let fixture = fixture();
    let refused = |detail, interval_ms| {
        fixture
            .handlers
            .watch_resource_usage
            .handle(WatchResourceUsageCommand {
                detail,
                interval_ms,
            })
    };

    assert!(matches!(
        refused(ResourceDetailView::Full, 100),
        Err(ResourceError::InvalidInput { ref field, .. }) if field == "intervalMs"
    ));
    assert!(refused(ResourceDetailView::Full, 60_001).is_err());
    assert!(refused(ResourceDetailView::Totals, 999).is_err());
    assert!(refused(ResourceDetailView::Totals, 3_600_001).is_err());
    assert!(refused(ResourceDetailView::Full, 500).is_ok());
    assert!(refused(ResourceDetailView::Totals, 3_600_000).is_ok());
}

#[test]
fn the_background_total_samples_at_once_then_every_interval() {
    let mut fixture = fixture();
    watch(&fixture, ResourceDetailView::Totals, 30_000);

    // First sample: no CPU yet, so the next one comes within a second.
    assert_eq!(tick(&fixture), Some(Duration::from_secs(1)));
    fixture.pass(Duration::from_secs(1));
    assert_eq!(tick(&fixture), Some(Duration::from_secs(30)));
    fixture.pass(Duration::from_secs(10));
    assert_eq!(tick(&fixture), Some(Duration::from_secs(20)));

    let published = fixture.published();
    assert_eq!(published.len(), 2);
    assert_eq!(published[0].usage.totals.cpu_percent, None);
    assert!(published[1].usage.totals.cpu_percent.is_some());
    assert!(
        published.iter().all(|sample| sample.usage.rows.is_empty()),
        "the total has no rows"
    );
}

#[test]
fn the_popover_samples_in_full_at_once_and_closing_it_goes_back_to_the_total() {
    let mut fixture = fixture();
    watch(&fixture, ResourceDetailView::Totals, 30_000);
    tick(&fixture);
    fixture.pass(Duration::from_secs(1));
    tick(&fixture);
    fixture.published();

    fixture.pass(Duration::from_secs(5));
    watch(&fixture, ResourceDetailView::Full, 2_000);
    assert_eq!(tick(&fixture), Some(Duration::from_secs(2)));
    fixture.pass(Duration::from_secs(2));
    assert_eq!(tick(&fixture), Some(Duration::from_secs(2)));
    let full = fixture.published();
    assert_eq!(full.len(), 2);
    assert!(full.iter().all(|sample| !sample.usage.rows.is_empty()));

    unwatch(&fixture, ResourceDetailView::Full);
    assert_eq!(tick(&fixture), Some(Duration::from_secs(30)));
    let back = fixture.published();
    assert_eq!(back.len(), 1);
    assert!(back[0].usage.rows.is_empty());
}

#[test]
fn with_the_total_off_closing_the_popover_stops_sampling_and_forgets_the_baseline() {
    let mut fixture = fixture();
    watch(&fixture, ResourceDetailView::Full, 2_000);
    tick(&fixture);
    fixture.pass(Duration::from_secs(1));
    tick(&fixture);

    unwatch(&fixture, ResourceDetailView::Full);
    let snapshots = fixture.stats.snapshots();
    assert_eq!(tick(&fixture), None);
    assert_eq!(fixture.stats.snapshots(), snapshots);

    fixture.published();
    fixture.pass(Duration::from_secs(600));
    watch(&fixture, ResourceDetailView::Full, 2_000);
    tick(&fixture);
    let reopened = fixture.published();
    assert_eq!(
        reopened[0].usage.totals.cpu_percent, None,
        "no average over the time nobody watched"
    );
}

#[test]
fn a_failed_sample_waits_a_whole_interval() {
    let mut fixture = fixture();
    fixture.stats.make_unavailable();
    watch(&fixture, ResourceDetailView::Totals, 30_000);

    assert_eq!(tick(&fixture), Some(Duration::from_secs(30)));
    assert!(fixture.published().is_empty());
}
