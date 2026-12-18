use std::path::PathBuf;
use std::time::Duration;

use resources::ProcessInfo;
use resources::wiring::{proc_fs_process_stats, system_process_stats};
use test_support::scratch_dir;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/infrastructure/fixtures/proc")
}

#[test]
fn every_process_is_read_from_its_stat_line() {
    let stats = proc_fs_process_stats(fixture(), 10, 4096, 100, None);

    let snapshot = stats.snapshot().expect("read");

    assert_eq!(snapshot.uptime(), Duration::from_millis(12_345_670));
    assert_eq!(snapshot.cpu_count(), 4);
    assert_eq!(snapshot.ticks_per_second(), 100);
    assert_eq!(
        snapshot.process(10),
        Some(&ProcessInfo {
            pid: 10,
            parent_pid: 1,
            session_id: 10,
            name: "tack-ide".to_owned(),
            start_ticks: 12_345,
            cpu_ticks: 300,
            resident_bytes: 5_000 * 4096,
        })
    );
    assert_eq!(stats.own_pid(), 10);
}

#[test]
fn the_cpu_count_is_the_online_cpus_this_app_may_use() {
    // The fixture's `stat` has 4 online CPUs; affinity or a cgroup quota may allow fewer.
    let cpus = |allowed: Option<u32>| {
        proc_fs_process_stats(fixture(), 10, 4096, 100, allowed)
            .snapshot()
            .expect("read")
            .cpu_count()
    };

    assert_eq!(cpus(None), 4);
    assert_eq!(cpus(Some(2)), 2);
    assert_eq!(cpus(Some(16)), 4);
}

#[test]
fn a_command_name_with_spaces_and_parentheses_is_read_whole() {
    let snapshot = proc_fs_process_stats(fixture(), 10, 4096, 100, None)
        .snapshot()
        .expect("read");

    let cli = snapshot.process(20).expect("pid 20");
    assert_eq!(cli.name, "my (odd) cli");
    assert_eq!(cli.parent_pid, 10);
    assert_eq!(cli.session_id, 20);
    assert_eq!(cli.cpu_ticks, 1_500);
    assert_eq!(cli.start_ticks, 20_000);
}

#[test]
fn zombies_and_folders_that_are_no_process_are_left_out() {
    let snapshot = proc_fs_process_stats(fixture(), 10, 4096, 100, None)
        .snapshot()
        .expect("read");

    assert!(snapshot.process(21).is_none(), "a zombie");
    assert!(snapshot.process(22).is_some());
    assert_eq!(snapshot.len(), 4);
}

#[test]
fn pss_comes_from_smaps_rollup_when_there_is_one() {
    let stats = proc_fs_process_stats(fixture(), 10, 4096, 100, None);

    assert_eq!(stats.proportional_memory(10), Some(12_500 * 1024));
    assert_eq!(stats.proportional_memory(20), None);
    assert_eq!(stats.proportional_memory(404), None);
}

#[test]
fn a_folder_without_uptime_is_unreadable_with_the_io_error_as_its_cause() {
    let empty = scratch_dir();

    let result = proc_fs_process_stats(empty.path().to_owned(), 1, 4096, 100, None).snapshot();

    let Err(resources::ResourceError::Unreadable { path, source }) = result else {
        panic!("unreadable: {result:?}");
    };
    assert!(path.ends_with("uptime"), "path: {path}");
    assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
}

#[test]
fn an_uptime_that_says_nothing_is_unavailable() {
    let proc = scratch_dir();
    std::fs::write(proc.path().join("uptime"), "nonsense\n").expect("uptime written");

    let result = proc_fs_process_stats(proc.path().to_owned(), 1, 4096, 100, None).snapshot();

    assert!(matches!(
        result,
        Err(resources::ResourceError::Unavailable(_))
    ));
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "reads the live /proc, Linux only (a macOS adapter is planned)"
)]
#[test]
fn the_live_proc_shows_this_process_and_its_memory() {
    let stats = system_process_stats();
    let me = std::process::id();

    let snapshot = stats.snapshot().expect("a /proc");

    let process = snapshot.process(me).expect("this test process");
    assert!(process.resident_bytes > 0);
    let allowed = std::thread::available_parallelism().map_or(u32::MAX, |count| {
        u32::try_from(count.get()).unwrap_or(u32::MAX)
    });
    assert!(snapshot.cpu_count() >= 1 && snapshot.cpu_count() <= allowed);
    assert!(snapshot.uptime() > Duration::ZERO);
    assert_eq!(stats.own_pid(), me);
    let pss = stats.proportional_memory(me).expect("its own smaps_rollup");
    assert!(pss > 0 && pss <= process.resident_bytes * 2);
}
