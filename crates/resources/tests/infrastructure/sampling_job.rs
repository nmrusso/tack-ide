use std::sync::Arc;
use std::time::Duration;

use resources::wiring::{ResourceHandlers, ResourcePorts, system_process_stats};
use resources::{
    ResourceDetailView, ResourceOwners, ResourceUsageSampled, SampleDetail, SessionProcess,
    TerminalProcess, UnwatchResourceUsageCommand, UsageOwner, WatchResourceUsageCommand,
};
use shared::{BroadcastEventBus, EventBus, SystemClock};
use test_support::{TIMEOUT, next_event};

/// No session or terminal: only the app (this test process) is measured.
struct NoOwners;

impl ResourceOwners for NoOwners {
    fn sessions(&self) -> Vec<SessionProcess> {
        Vec::new()
    }

    fn terminals(&self) -> Vec<TerminalProcess> {
        Vec::new()
    }
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "reads the live /proc, Linux only (a macOS adapter is planned)"
)]
#[test]
fn the_job_samples_while_watched_and_sleeps_otherwise() {
    let bus = Arc::new(BroadcastEventBus::<ResourceUsageSampled>::default());
    let mut sampled = bus.subscribe();
    let handlers = ResourceHandlers::build(ResourcePorts {
        stats: system_process_stats(),
        owners: Arc::new(NoOwners),
        clock: Arc::new(SystemClock),
        sampled: bus,
    });
    let job = handlers.start_sampling().expect("started");
    assert!(
        next_event(&mut sampled, Duration::from_millis(300)).is_none(),
        "nobody watches"
    );

    handlers
        .watch_resource_usage
        .handle(WatchResourceUsageCommand {
            detail: ResourceDetailView::Full,
            interval_ms: 500,
        })
        .expect("watched");

    let first = next_event(&mut sampled, TIMEOUT).expect("a sample at once");
    assert_eq!(first.usage.detail, SampleDetail::Full);
    assert_eq!(first.usage.totals.cpu_percent, None);
    let app = first.usage.rows.last().expect("the app's row");
    assert_eq!(app.owner, UsageOwner::App);
    assert!(app.process_count >= 1 && app.memory_bytes > 0);
    let second = next_event(&mut sampled, TIMEOUT).expect("a second sample");
    assert!(second.usage.totals.cpu_percent.is_some());

    handlers
        .unwatch_resource_usage
        .handle(UnwatchResourceUsageCommand {
            detail: ResourceDetailView::Full,
        });
    // One under way may still arrive; then nothing.
    next_event(&mut sampled, Duration::from_millis(200));
    assert!(next_event(&mut sampled, Duration::from_millis(1_200)).is_none());

    job.stop();
}

#[test]
fn stopping_the_job_ends_its_thread_before_returning() {
    let bus = Arc::new(BroadcastEventBus::<ResourceUsageSampled>::default());
    let handlers = ResourceHandlers::build(ResourcePorts {
        stats: system_process_stats(),
        owners: Arc::new(NoOwners),
        clock: Arc::new(SystemClock),
        sampled: bus.clone(),
    });
    let job = handlers.start_sampling().expect("started");
    // Only the job's thread holds the module's handlers now (and with them the bus).
    drop(handlers);

    job.stop();

    // Deterministic: no waiting, the thread was joined.
    assert_eq!(
        Arc::strong_count(&bus),
        1,
        "the job's thread is still running"
    );
    job.stop();
}
