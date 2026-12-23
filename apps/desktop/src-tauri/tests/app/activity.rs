//! The activity pipeline the composition root owns: the hook listener on the app's socket, the
//! `tack-hook` program next to the app, and the `ActivityHook` new sessions get.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use providers::wiring::HookListener;
use providers::{ActivityReported, ClaudeHook, ProviderActivity};
use shared::{BroadcastEventBus, EventBus, FixedClock};
use tack_ide_lib::activity::{Activity, dev_target_dir, hook_program_for, hook_program_next_to};
use test_support::{
    HookStream, ScratchDir, TIMEOUT, fixed_clock, hook_socket_dir, hook_socket_in, next_event,
};

const SESSION_ID: &str = "0190aaaa-0000-7000-8000-000000000001";

/// A scratch dir under `/tmp` on Unix: the hook socket lives in it, and a Unix socket path is
/// limited to ~108 bytes (on Windows the hook's pipe lives elsewhere).
fn short_scratch() -> ScratchDir {
    hook_socket_dir()
}

/// Where the hook listener listens: a socket in `dir`, or on Windows a pipe of its own (asked
/// once per test: each call names another).
fn socket_in(dir: &ScratchDir) -> PathBuf {
    hook_socket_in(dir.path())
}

/// Whether a listener answers at `socket`.
fn listens(socket: &Path) -> bool {
    HookStream::connect(socket).is_ok()
}

/// A stand-in `tack-hook` program in `dir`.
fn hook_program_in(dir: &ScratchDir) -> PathBuf {
    dir.write(Activity::HOOK_PROGRAM, "#!/bin/sh\n")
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
    let mut stream = HookStream::connect(socket).expect("connect");
    let mut frame = u32::try_from(body.len())
        .expect("small")
        .to_be_bytes()
        .to_vec();
    frame.extend_from_slice(body.as_bytes());
    stream.write_all(&frame).expect("frame");
}

#[test]
fn the_hook_program_is_tack_hook() {
    assert_eq!(
        Activity::HOOK_PROGRAM,
        format!("tack-hook{}", std::env::consts::EXE_SUFFIX)
    );
}

#[test]
fn the_hook_program_is_looked_up_next_to_the_app() {
    let dir = short_scratch();
    let app = dir.path().join("tack-ide");

    assert_eq!(hook_program_next_to(&app), None);

    let program = hook_program_in(&dir);
    assert_eq!(hook_program_next_to(&app), Some(program));
}

#[test]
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
fn a_directory_named_like_the_hook_is_not_the_hook() {
    let dir = short_scratch();
    fs::create_dir_all(dir.path().join(Activity::HOOK_PROGRAM)).expect("dir");

    assert_eq!(hook_program_for(&dir.path().join("tack-ide"), None), None);
}

#[test]
fn with_the_program_sessions_get_a_hook_to_the_listening_socket() {
    let dir = short_scratch();
    let program = hook_program_in(&dir);

    let socket = socket_in(&dir);
    let activity = Activity::start_with(socket.clone(), Some(program.clone()), clock(), bus());

    let hook = activity.hook().expect("hook");
    assert_eq!(hook.program(), program);
    assert_eq!(hook.socket(), socket);
    assert!(listens(&socket));
    activity.stop();
}

#[test]
fn hook_frames_reach_the_activity_source() {
    let dir = short_scratch();
    let socket = socket_in(&dir);
    let activity =
        Activity::start_with(socket.clone(), Some(hook_program_in(&dir)), clock(), bus());
    let mut events = activity.source().subscribe();

    send_stop(&socket);

    let event = next_event(&mut events, TIMEOUT).expect("activity");
    assert_eq!(event.session_id.to_string(), SESSION_ID);
    let ProviderActivity::Claude(claude) = event.activity else {
        panic!("not a Claude activity");
    };
    assert!(matches!(claude.hook, ClaudeHook::Stop { .. }));
}

#[test]
fn stop_closes_the_socket() {
    let dir = short_scratch();
    let socket = socket_in(&dir);
    let activity =
        Activity::start_with(socket.clone(), Some(hook_program_in(&dir)), clock(), bus());

    activity.stop();

    assert!(!listens(&socket));
    #[cfg(unix)]
    assert!(!socket.exists());
}

#[test]
fn claudes_hook_settings_go_through_this_runs_file_which_stop_removes() {
    let dir = short_scratch();
    let folder = dir.path().join("hooks");
    let activity =
        Activity::start_with(socket_in(&dir), Some(hook_program_in(&dir)), clock(), bus())
            .with_hook_settings_in(&folder);
    let file = folder.join(format!("claude-{}.json", std::process::id()));
    assert_eq!(
        activity.hook().expect("hook").settings_file(),
        Some(file.as_path())
    );
    fs::create_dir_all(&folder).expect("folder");
    fs::write(&file, "{}").expect("written by a launch");

    activity.stop();

    assert!(!file.exists());
}

#[test]
fn the_settings_files_of_runs_that_are_gone_are_removed_at_start() {
    let dir = short_scratch();
    let folder = dir.path().join("hooks");
    fs::create_dir_all(&folder).expect("folder");
    let mut ended = std::process::Command::new(test_support::fake_program_playing("silent"))
        .spawn()
        .expect("started");
    let ended_pid = ended.id();
    ended.wait().expect("ended");
    drop(ended);
    let gone = folder.join(format!("claude-{ended_pid}.json"));
    let running = folder.join(format!("claude-{}.json", std::process::id()));
    let other = folder.join("notes.json");
    for file in [&gone, &running, &other] {
        fs::write(file, "{}").expect("written");
    }

    let activity =
        Activity::start_with(socket_in(&dir), Some(hook_program_in(&dir)), clock(), bus())
            .with_hook_settings_in(&folder);

    assert!(!gone.exists(), "an ended run's file is removed");
    assert!(running.exists() && other.exists());
    activity.stop();
}

#[test]
fn without_the_program_there_is_no_listener_and_no_hook() {
    let dir = short_scratch();

    let socket = socket_in(&dir);
    let activity = Activity::start_with(socket.clone(), None, clock(), bus());

    assert_eq!(activity.hook(), None);
    assert!(!listens(&socket));
}

#[test]
fn when_the_socket_is_taken_sessions_get_no_hook() {
    let dir = short_scratch();
    let socket = socket_in(&dir);
    let _other_app = HookListener::start(socket.clone(), clock(), bus()).expect("other app");

    let activity = Activity::start_with(socket, Some(hook_program_in(&dir)), clock(), bus());

    assert_eq!(activity.hook(), None);
}

#[test]
fn the_activity_bus_holds_a_burst_of_hooks_much_larger_than_the_default() {
    let capacity = std::hint::black_box(Activity::CAPACITY);
    assert!(capacity >= 16 * BroadcastEventBus::<()>::DEFAULT_CAPACITY);
}
