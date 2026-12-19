use std::thread;
use std::time::{Duration, Instant};

use assist::{
    AssistError, AssistFailure, AssistFailureKind, AssistProgress, CancelAllAssistsCommand,
    CancelAssistCommand, EngineEvent, StartAssistCommand,
};
use providers::ProviderKindView;

use test_support::{TIMEOUT, drain, eventually};

use crate::fakes::World;
use crate::start_assist::edit;

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn cancelling_a_running_request_asks_its_run_to_stop() {
    let world = World::new();
    let mut progress = world.progress();
    let started = world
        .handlers
        .start_assist
        .handle(edit("x"))
        .expect("started");

    world
        .handlers
        .cancel_assist
        .handle(CancelAssistCommand {
            request_id: started.request_id.clone(),
        })
        .expect("cancelled");

    assert!(world.claude.last_run().cancellation.is_cancelled());
    world.claude.report(EngineEvent::Failed(AssistFailure::new(
        AssistFailureKind::Cancelled,
        "Cancelled.",
    )));
    let events = drain(&mut progress);
    assert!(matches!(
        &events[..],
        [event] if event.request_id.to_string() == started.request_id
            && matches!(&event.progress, AssistProgress::Failed(failure) if failure.is_cancellation())
    ));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn cancelling_a_finished_or_unknown_request_does_nothing_and_a_malformed_id_is_refused() {
    let world = World::new();
    let started = world
        .handlers
        .start_assist
        .handle(edit("x"))
        .expect("started");
    world.claude.report(EngineEvent::Failed(AssistFailure::new(
        AssistFailureKind::Failed,
        "boom",
    )));

    let cancel = |request_id: &str| {
        world.handlers.cancel_assist.handle(CancelAssistCommand {
            request_id: request_id.to_owned(),
        })
    };
    assert!(cancel(&started.request_id).is_ok());
    assert!(
        !world.claude.last_run().cancellation.is_cancelled(),
        "it had ended"
    );
    assert!(cancel("0190a5e2-0000-7000-8000-000000000000").is_ok());
    assert!(matches!(
        cancel("not-an-id"),
        Err(AssistError::InvalidInput { ref field, .. }) if field == "requestId"
    ));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn cancelling_all_stops_every_running_request() {
    let world = World::new();
    for _ in 0..2 {
        world
            .handlers
            .start_assist
            .handle(edit("x"))
            .expect("started");
    }

    let asked = Instant::now();
    let cancelled = world
        .handlers
        .cancel_all_assists
        .handle(CancelAllAssistsCommand {
            wait_for_end: Duration::from_millis(100),
        });

    assert_eq!(cancelled, 2);
    assert!(
        asked.elapsed() >= Duration::from_millis(100),
        "it waited for runs that never end, up to its bound"
    );
    assert!(
        world
            .claude
            .runs()
            .iter()
            .all(|run| run.cancellation.is_cancelled())
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn cancelling_all_returns_once_every_run_ended() {
    let world = World::new();
    let mut progress = world.progress();
    world
        .handlers
        .start_assist
        .handle(edit("x"))
        .expect("started");
    let run = world.claude.last_run();
    let cancel_all = world.handlers.cancel_all_assists.clone();
    let waiting = thread::spawn(move || {
        let cancelled = cancel_all.handle(CancelAllAssistsCommand {
            wait_for_end: Duration::from_secs(60),
        });
        (cancelled, Instant::now())
    });

    // The engine's run notices the cancellation and ends, as a real one does.
    assert!(
        eventually(TIMEOUT, || run.cancellation.is_cancelled()),
        "never cancelled"
    );
    let ended = Instant::now();
    world.claude.report(EngineEvent::Failed(AssistFailure::new(
        AssistFailureKind::Cancelled,
        "Cancelled.",
    )));
    let (cancelled, returned) = waiting.join().expect("returned");

    assert_eq!(cancelled, 1);
    assert!(returned >= ended, "it returned before the run ended");
    assert!(
        returned - ended < TIMEOUT,
        "it waited past the end: {:?}",
        returned - ended
    );
    assert!(matches!(
        &drain(&mut progress)[..],
        [event] if matches!(&event.progress, AssistProgress::Failed(failure) if failure.is_cancellation())
    ));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn cancelling_all_wakes_when_the_last_run_ends() {
    let world = World::new();
    for provider in [ProviderKindView::Claude, ProviderKindView::Codex] {
        world
            .handlers
            .start_assist
            .handle(StartAssistCommand {
                provider: Some(provider),
                ..edit("x")
            })
            .expect("started");
    }
    let cancel_all = world.handlers.cancel_all_assists.clone();
    let waiting = thread::spawn(move || {
        let cancelled = cancel_all.handle(CancelAllAssistsCommand {
            wait_for_end: Duration::from_secs(60),
        });
        (cancelled, Instant::now())
    });

    // The runs notice the cancellation and end one after the other, as real ones do.
    assert!(
        eventually(TIMEOUT, || world
            .codex
            .last_run()
            .cancellation
            .is_cancelled()),
        "never cancelled"
    );
    let cancelled = || AssistFailure::new(AssistFailureKind::Cancelled, "Cancelled.");
    world.claude.report(EngineEvent::Failed(cancelled()));
    let last_ended = Instant::now();
    world.codex.report(EngineEvent::Failed(cancelled()));
    let (cancelled, returned) = waiting.join().expect("returned");

    assert_eq!(cancelled, 2);
    assert!(
        returned >= last_ended,
        "it returned before the last run ended"
    );
    assert!(
        returned - last_ended < TIMEOUT,
        "it slept past the last end: {:?}",
        returned - last_ended
    );
}
