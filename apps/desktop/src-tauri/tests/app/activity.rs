//! The activity pipeline the composition root owns: the hook listener on the app's socket, the
//! `tack-hook` program next to the app, and the `ActivityHook` new sessions get.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use test_support::unix::UnixStream;

use providers::wiring::HookListener;
use providers::{ActivityReported, ClaudeHook, ProviderActivity};
use shared::{BroadcastEventBus, EventBus, FixedClock};
use tack_ide_lib::activity::{Activity, dev_target_dir, hook_program_for, hook_program_next_to};
use test_support::{ScratchDir, TIMEOUT, fixed_clock, next_event, scratch_dir_in};

const SESSION_ID: &str = "0190aaaa-0000-7000-8000-000000000001";

/// A scratch dir under `/tmp`: the hook socket lives in it, and a Unix socket path is limited
/// to ~108 bytes.
fn short_scratch() -> ScratchDir {
    scratch_dir_in(Path::new("/tmp"))
}

fn socket_in(dir: &ScratchDir) -> PathBuf {
    dir.path().join("tack-ide").join("hooks.sock")
}

/// A stand-in `tack-hook` program in `dir`.
fn hook_program_in(dir: &ScratchDir) -> PathBuf {
    dir.write("tack-hook", "#!/bin/sh\n")
}

fn bus() -> Arc<dyn EventBus<ActivityReported>> {
    Arc::new(BroadcastEventBus::<ActivityReported>::default())
}

fn clock() -> Arc<FixedClock> {
    fixed_clock(0)
}

fn send_stop(socket: &Path) {
    let body = serde_json::json!({
        "v": 1,
        "provider": "claude",
        "session_id": SESSION_ID,
        "payload": { "hook_event_name": "Stop" },
    })
    .to_string();
    let mut stream = UnixStream::connect(socket).expect("connect");
    let length = u32::try_from(body.len()).expect("small");
    stream.write_all(&length.to_be_bytes()).expect("length");
    stream.write_all(body.as_bytes()).expect("body");
}

#[test]
fn the_hook_program_is_tack_hook() {
    assert_eq!(Activity::HOOK_PROGRAM, "tack-hook");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn the_hook_program_is_looked_up_next_to_the_app() {
    let dir = short_scratch();
    let app = dir.path().join("tack-ide");

    assert_eq!(hook_program_next_to(&app), None);

    let program = hook_program_in(&dir);
    assert_eq!(hook_program_next_to(&app), Some(program));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn a_bundled_hook_next_to_the_app_wins_over_the_dev_target_dir() {
    let bundle = short_scratch();
    let target = short_scratch();
    let bundled = hook_program_in(&bundle);
    hook_program_in(&target);

    assert_eq!(
        hook_program_for(&bundle.path().join("tack-ide"), Some(target.path())),
        Some(bundled)
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn in_development_the_hook_is_found_in_the_cargo_target_dir() {
    let elsewhere = short_scratch();
    let target = short_scratch();
    let built = hook_program_in(&target);

    assert_eq!(
        hook_program_for(
            &elsewhere.path().join("deps").join("tack-ide"),
            Some(target.path())
        ),
        Some(built)
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn without_a_bundled_hook_or_a_dev_target_dir_there_is_none() {
    let elsewhere = short_scratch();
    let empty_target = short_scratch();
    let app = elsewhere.path().join("tack-ide");

    assert_eq!(hook_program_for(&app, None), None);
    assert_eq!(hook_program_for(&app, Some(empty_target.path())), None);
}

#[test]
fn a_debug_build_looks_in_its_cargo_target_dir() {
    let target = dev_target_dir().expect("debug build");

    assert!(target.ends_with("debug"), "{}", target.display());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn a_directory_named_like_the_hook_is_not_the_hook() {
    let dir = short_scratch();
    fs::create_dir_all(dir.path().join("tack-hook")).expect("dir");

    assert_eq!(hook_program_for(&dir.path().join("tack-ide"), None), None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn with_the_program_sessions_get_a_hook_to_the_listening_socket() {
    let dir = short_scratch();
    let program = hook_program_in(&dir);

    let activity = Activity::start_with(socket_in(&dir), Some(program.clone()), clock(), bus());

    let hook = activity.hook().expect("hook");
    assert_eq!(hook.program(), program);
    assert_eq!(hook.socket(), socket_in(&dir));
    assert!(socket_in(&dir).exists());
    activity.stop();
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn hook_frames_reach_the_activity_source() {
    let dir = short_scratch();
    let activity =
        Activity::start_with(socket_in(&dir), Some(hook_program_in(&dir)), clock(), bus());
    let mut events = activity.source().subscribe();

    send_stop(&socket_in(&dir));

    let event = next_event(&mut events, TIMEOUT).expect("activity");
    assert_eq!(event.session_id.to_string(), SESSION_ID);
    let ProviderActivity::Claude(claude) = event.activity else {
        panic!("not a Claude activity");
    };
    assert_eq!(claude.hook, ClaudeHook::Stop);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn stop_closes_the_socket() {
    let dir = short_scratch();
    let activity =
        Activity::start_with(socket_in(&dir), Some(hook_program_in(&dir)), clock(), bus());

    activity.stop();

    assert!(!socket_in(&dir).exists());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn without_the_program_there_is_no_listener_and_no_hook() {
    let dir = short_scratch();

    let activity = Activity::start_with(socket_in(&dir), None, clock(), bus());

    assert_eq!(activity.hook(), None);
    assert!(!socket_in(&dir).exists());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn when_the_socket_is_taken_sessions_get_no_hook() {
    let dir = short_scratch();
    let _other_app = HookListener::start(socket_in(&dir), clock(), bus()).expect("other app");

    let activity =
        Activity::start_with(socket_in(&dir), Some(hook_program_in(&dir)), clock(), bus());

    assert_eq!(activity.hook(), None);
}

#[test]
fn the_activity_bus_holds_a_burst_of_hooks_much_larger_than_the_default() {
    let capacity = std::hint::black_box(Activity::CAPACITY);
    assert!(capacity >= 16 * BroadcastEventBus::<()>::DEFAULT_CAPACITY);
}
