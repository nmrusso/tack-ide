use std::sync::Arc;
use std::time::Duration;

use assist::EngineReport;
use assist::wiring::claude_headless;
use test_support::{TIMEOUT, eventually, eventually_some};

use crate::support::{FakeRun, fake_cli};

const MINUTE: Duration = Duration::from_secs(60);

/// The pid the fake CLI recorded, once it did.
fn recorded_pid(fake: &FakeRun) -> i32 {
    eventually_some(TIMEOUT, || fake.pid("pid")).expect("the fake never recorded its pid")
}

/// Whether `pid` is gone for good soon: not running and not left as a zombie (reaped).
fn reaped(pid: i32) -> bool {
    let pid = u32::try_from(pid).expect("a pid");
    eventually(TIMEOUT, || !test_support::process_exists(pid))
}

/// The supervisor owns the CLI: however it ends before reaping it — its thread cannot start
/// (the supervisor is dropped unstarted) or it stops on the way, as here — the CLI's group is
/// killed and the CLI reaped.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_supervisor_that_ends_before_reaping_kills_and_reaps_the_cli() {
    let fake = FakeRun::new();
    let report: EngineReport = Arc::new(|event| panic!("the supervisor stops at {event:?}"));

    claude_headless(
        fake_cli(),
        fake.environment(Some("claude_tool_then_hang.jsonl"), "", 0),
    )
    .start(fake.run("x", MINUTE), report)
    .expect("started");
    let cli = recorded_pid(&fake);

    assert!(reaped(cli), "the CLI is killed and reaped");
    if let Some(child) = fake.pid("child") {
        assert!(reaped(child), "what it started is gone");
    }
}
