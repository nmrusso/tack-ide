use std::time::Duration;

use resources::{ResourceDetailView, UnwatchResourceUsageCommand, WatchResourceUsageCommand};

use crate::fakes::fixture;
use crate::watching::{tick, watch};

#[test]
fn cpu_is_the_share_of_the_whole_machine_between_two_samples() {
    let mut fixture = fixture();
    watch(&fixture, ResourceDetailView::Full, 2_000);
    tick(&fixture);
    fixture.pass(Duration::from_secs(2));
    // In 2 s on 8 cores: claude 3 s of CPU (1.5 cores), its MCP server 0.5 s, the webview 0.4 s.
    fixture.stats.burn(20, 300);
    fixture.stats.burn(21, 50);
    fixture.stats.burn(11, 40);
    tick(&fixture);

    let sample = fixture.published().pop().expect("a sample").usage;
    let session = &sample.rows[0];
    assert_eq!(session.cpu_percent, Some(21.875));
    assert_eq!(session.top[0].cpu_percent, Some(18.75));
    assert_eq!(sample.rows[1].cpu_percent, Some(0.0));
    let app = sample.rows.last().expect("app row");
    assert_eq!(app.owner, resources::UsageOwner::App);
    assert_eq!(app.cpu_percent, Some(2.5));
    assert_eq!(sample.totals.cpu_percent, Some(24.375));
}

#[test]
fn a_process_that_ended_between_samples_is_simply_gone() {
    let mut fixture = fixture();
    watch(&fixture, ResourceDetailView::Full, 2_000);
    tick(&fixture);
    fixture.pass(Duration::from_secs(2));
    fixture.stats.end(21);
    fixture.stats.run(22, 20, 20, "rg", 40, 10);
    tick(&fixture);

    let sample = fixture.published().pop().expect("a sample").usage;
    let session = &sample.rows[0];
    let pids: Vec<u32> = session.top.iter().map(|process| process.pid).collect();
    assert_eq!(pids, vec![22, 20]);
    assert_eq!(session.process_count, 2);
    assert_eq!(session.memory_bytes, 410);
    // `rg` started since the last sample: all its CPU time counts.
    assert_eq!(session.cpu_percent, Some(2.5));
}

#[test]
fn memory_is_pss_where_readable_and_rss_elsewhere() {
    let mut fixture = fixture();
    fixture.stats.set_pss(20, 120);
    fixture.stats.set_pss(11, 80);
    watch(&fixture, ResourceDetailView::Full, 2_000);
    tick(&fixture);

    let sample = fixture.published().pop().expect("a sample").usage;
    assert_eq!(sample.rows[0].memory_bytes, 120 + 100);
    let app = sample.rows.last().expect("app row");
    assert_eq!(app.memory_bytes, 300 + 80);
    assert_eq!(sample.totals.memory_bytes, 220 + 50 + 380);
    assert_eq!(app.top.len(), 2);
}

#[test]
fn a_watch_change_during_a_sample_is_not_recorded_against_the_new_watchers() {
    let mut fixture = fixture();
    watch(&fixture, ResourceDetailView::Full, 2_000);
    tick(&fixture);
    fixture.pass(Duration::from_secs(1));
    assert_eq!(tick(&fixture), Some(Duration::from_secs(2)));
    fixture.pass(Duration::from_secs(2));
    // The popover closes and opens again while the next sample is being taken.
    let handlers = fixture.handlers.clone();
    fixture.stats.during_next_snapshot(move || {
        handlers
            .unwatch_resource_usage
            .handle(UnwatchResourceUsageCommand {
                detail: ResourceDetailView::Full,
            });
        handlers
            .watch_resource_usage
            .handle(WatchResourceUsageCommand {
                detail: ResourceDetailView::Full,
                interval_ms: 2_000,
            })
            .expect("watched");
    });

    // A popover that opens samples at once: the sample under way does not count for it.
    assert_eq!(tick(&fixture), Some(Duration::ZERO));
    tick(&fixture);

    assert_eq!(fixture.published().len(), 4);
}
