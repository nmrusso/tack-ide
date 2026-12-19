//! The live process table (`system_process_stats`: `/proc` on Linux, `libproc` on macOS,
//! `sysinfo` on Windows), on this test process and a busy child of it.

use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use resources::ProcessSnapshot;
use resources::wiring::system_process_stats;
#[cfg(unix)]
use test_support::unix::own_cpu_secs;
use test_support::{TIMEOUT, eventually_some};

/// CPU seconds of `pid` in `snapshot`.
fn cpu_secs(snapshot: &ProcessSnapshot, pid: u32) -> Option<f64> {
    let process = snapshot.process(pid)?;
    Some(process.cpu_ticks as f64 / snapshot.ticks_per_second() as f64)
}

/// This process's CPU time so far, in seconds, as Windows counts it (PowerShell reads
/// `GetProcessTimes` for it, apart from the adapter under test).
#[cfg(windows)]
fn own_cpu_secs() -> f64 {
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command"])
        .arg(format!(
            "(Get-Process -Id {}).TotalProcessorTime.Ticks",
            std::process::id()
        ))
        .stdin(Stdio::null())
        .output()
        .expect("powershell");
    let ticks: u64 = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .expect("100 ns ticks");
    ticks as f64 / 10_000_000.0
}

/// A shell that runs `script`: `/bin/sh -c`, or `cmd.exe /c` on Windows.
fn shell(script: &str) -> Command {
    #[cfg(unix)]
    {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]);
        command
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;

        let mut command = Command::new("cmd.exe");
        command.raw_arg(format!("/d /c \"{script}\""));
        command
    }
}

/// A shell that keeps one core busy until it is killed.
struct BusyChild(Child);

impl BusyChild {
    fn start() -> Self {
        let busy = if cfg!(windows) {
            "for /l %i in (0,0,1) do rem"
        } else {
            "while :; do :; done"
        };
        let child = shell(busy)
            .stdin(Stdio::null())
            .spawn()
            .expect("busy child");
        Self(child)
    }

    fn pid(&self) -> u32 {
        self.0.id()
    }
}

impl Drop for BusyChild {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
}

#[test]
fn the_live_table_shows_this_process_and_its_memory() {
    let stats = system_process_stats();
    let me = std::process::id();

    let snapshot = stats.snapshot().expect("a process table");

    let process = snapshot.process(me).expect("this test process");
    assert!(process.resident_bytes > 0);
    assert!(!process.name.is_empty());
    let allowed = std::thread::available_parallelism().map_or(u32::MAX, |count| {
        u32::try_from(count.get()).unwrap_or(u32::MAX)
    });
    assert!(snapshot.cpu_count() >= 1 && snapshot.cpu_count() <= allowed);
    assert!(snapshot.uptime() > Duration::ZERO);
    assert_eq!(stats.own_pid(), me);
    let memory = stats.proportional_memory(me).expect("its own memory");
    // PSS never exceeds RSS by much; macOS's footprint counts compressed pages RSS does not.
    #[cfg(target_os = "linux")]
    assert!(memory > 0 && memory <= process.resident_bytes * 2);
    #[cfg(not(target_os = "linux"))]
    assert!(memory > 0);
}

#[test]
fn cpu_time_is_counted_as_the_kernel_counts_it() {
    let stats = system_process_stats();
    let me = std::process::id();
    // Some CPU time of its own, so a wrong unit (the Mach timebase of Apple Silicon is 1/24 µs)
    // shows as a factor, not as noise.
    let busy_until = Instant::now() + Duration::from_millis(300);
    let mut spins: u64 = 0;
    while Instant::now() < busy_until {
        spins = std::hint::black_box(spins.wrapping_add(1));
    }

    let before = own_cpu_secs();
    let snapshot = stats.snapshot().expect("a process table");
    let after = own_cpu_secs();

    let measured = cpu_secs(&snapshot, me).expect("this test process");
    // Clock ticks on Linux are 10 ms; Windows counts CPU time at its clock interrupt (15.6 ms)
    // and the adapter in whole milliseconds.
    assert!(
        measured >= before - 0.02 && measured <= after + 0.02,
        "{measured} s measured, the kernel counted {before}–{after} s"
    );
}

#[test]
fn a_busy_child_is_measured_in_its_parent_s_tree_and_session() {
    let stats = system_process_stats();
    let me = std::process::id();
    let child = BusyChild::start();
    let started = Instant::now();

    let (snapshot, busy) = eventually_some(TIMEOUT, || {
        let snapshot = stats.snapshot().ok()?;
        let busy = cpu_secs(&snapshot, child.pid()).filter(|secs| *secs >= 0.2)?;
        Some((snapshot, busy))
    })
    .expect("the child used CPU time");
    let elapsed = started.elapsed().as_secs_f64();

    let process = snapshot.process(child.pid()).expect("the child");
    let parent = snapshot.process(me).expect("this test process");
    assert_eq!(process.parent_pid, me);
    assert_eq!(process.session_id, parent.session_id);
    // One thread: never more CPU time than time went by.
    assert!(busy <= elapsed + 0.05, "{busy} s of CPU in {elapsed} s");
    assert!(process.resident_bytes > 0);
    assert!(
        stats
            .proportional_memory(child.pid())
            .is_some_and(|bytes| bytes > 0)
    );
}

#[test]
fn a_process_that_ended_is_not_in_the_table() {
    let stats = system_process_stats();
    let mut child = shell("exit 0").spawn().expect("child");
    let pid = child.id();
    child.wait().expect("reaped");
    // On Windows an ended process stays in the table while a handle to it is open.
    drop(child);

    let snapshot = stats.snapshot().expect("a process table");

    assert!(snapshot.process(pid).is_none());
    assert_eq!(stats.proportional_memory(pid), None);
}

#[test]
fn a_zombie_is_left_out() {
    let stats = system_process_stats();
    let mut child = BusyChild::start();
    let pid = child.pid();
    assert!(
        eventually_some(TIMEOUT, || stats.snapshot().ok()?.process(pid).map(|_| ())).is_some(),
        "the child is in the table"
    );
    // Killed and not reaped yet: a zombie until `wait` (on Windows, an ended process whose
    // handle `child` still holds).
    child.0.kill().expect("killed");

    let left_out = eventually_some(TIMEOUT, || {
        stats
            .snapshot()
            .ok()
            .filter(|snapshot| snapshot.process(pid).is_none())
    });

    assert!(left_out.is_some(), "the zombie is still measured");
}
