use std::ffi::c_char;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use libproc::pid_rusage::{RUsageInfoV2, pidrusage};
use libproc::proc_pid::{kproc_info_raw, pidinfo};
use libproc::processes::{ProcFilter, pids_by_type};
use libproc::task_info::TaskAllInfo;
use nix::unistd::{Pid, getsid};

use crate::domain::model::process_snapshot::ProcessSnapshot;
use crate::domain::services::process_stats::ProcessStats;
use crate::domain::types::process_info::ProcessInfo;
use crate::domain::types::resource_error::ResourceError;

/// Start and CPU times are counted in microseconds.
const TICKS_PER_SECOND: u64 = 1_000_000;

/// A zombie's state (`SZOMB` of `<sys/proc.h>`): exited, holding nothing any more.
const ZOMBIE: u32 = 5;

/// `ProcessStats` on macOS's process table, through `libproc`:
///
/// - every pid (`proc_listpids`), each with its parent, name, start time, CPU time and resident
///   size (`proc_pidinfo(PROC_PIDTASKALLINFO)`) and its process session (`getsid`);
/// - a process of another user (a `sudo` the agent ran) cannot be measured: it keeps its place in
///   the tree (`sysctl(KERN_PROC_PID)`: parent, name, start time) with no CPU or memory;
/// - memory is the physical footprint (`proc_pid_rusage`: Activity Monitor's Memory column),
///   which stands where Linux has PSS.
///
/// CPU times come in Mach absolute time units (nanoseconds on Intel, 1/24 µs on Apple Silicon),
/// converted with the timebase's frequency (`hw.tbfrequency`, read once). Times are microseconds
/// since 1970 (start times are wall-clock times there), so the snapshot's "uptime" is the time
/// since 1970 too: only differences between two snapshots matter.
pub(crate) struct LibprocProcessStats {
    own_pid: u32,
    /// Mach absolute time units in a second.
    timebase_hz: u64,
    /// The CPUs the app may use (online ones; macOS has no cgroup quota).
    cpu_count: u32,
}

impl LibprocProcessStats {
    /// This process, the timebase of this machine and its online CPUs (read once).
    pub(crate) fn system() -> Self {
        let cpu_count = std::thread::available_parallelism()
            .ok()
            .map_or(1, |count| u32::try_from(count.get()).unwrap_or(u32::MAX));
        Self {
            own_pid: std::process::id(),
            timebase_hz: timebase_hz(),
            cpu_count,
        }
    }

    /// `pid` as the table shows it now; `None` when it is gone, a zombie or not readable.
    fn process(&self, pid: u32) -> Option<ProcessInfo> {
        // 0 is the kernel (`kernel_task`), and `getsid(0)` would ask about this process.
        let raw = i32::try_from(pid).ok().filter(|pid| *pid > 0)?;
        // A zombie has no session any more: `ESRCH` leaves it out here.
        let session_id = u32::try_from(getsid(Some(Pid::from_raw(raw))).ok()?.as_raw()).ok()?;
        if let Ok(info) = pidinfo::<TaskAllInfo>(raw, 0) {
            let bsd = &info.pbsd;
            if bsd.pbi_status == ZOMBIE {
                return None;
            }
            let name = text(&bsd.pbi_name);
            return Some(ProcessInfo {
                pid,
                parent_pid: bsd.pbi_ppid,
                session_id,
                name: if name.is_empty() {
                    text(&bsd.pbi_comm)
                } else {
                    name
                },
                start_ticks: micros(bsd.pbi_start_tvsec, bsd.pbi_start_tvusec),
                cpu_ticks: self.cpu_micros(
                    info.ptinfo
                        .pti_total_user
                        .saturating_add(info.ptinfo.pti_total_system),
                ),
                resident_bytes: info.ptinfo.pti_resident_size,
            });
        }
        // Another user's: only `sysctl` answers for it.
        let info = kproc_info_raw(raw).ok()?;
        if u32::try_from(info.kp_proc.p_stat).ok() == Some(ZOMBIE) {
            return None;
        }
        let start = info.kp_proc.p_un;
        Some(ProcessInfo {
            pid,
            parent_pid: u32::try_from(info.kp_eproc.e_ppid).ok()?,
            session_id,
            name: text(&info.kp_proc.p_comm),
            start_ticks: micros(
                u64::try_from(start.tv_sec).unwrap_or(0),
                u64::try_from(start.tv_usec).unwrap_or(0),
            ),
            cpu_ticks: 0,
            resident_bytes: 0,
        })
    }

    /// Mach absolute time units in microseconds.
    fn cpu_micros(&self, units: u64) -> u64 {
        let micros =
            u128::from(units) * u128::from(TICKS_PER_SECOND) / u128::from(self.timebase_hz.max(1));
        u64::try_from(micros).unwrap_or(u64::MAX)
    }
}

impl ProcessStats for LibprocProcessStats {
    fn snapshot(&self) -> Result<ProcessSnapshot, ResourceError> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| ResourceError::Unavailable("the clock is before 1970".to_owned()))?;
        let pids = pids_by_type(ProcFilter::All)
            .map_err(|error| ResourceError::Unavailable(format!("no process list: {error}")))?;
        // Gone since it was listed: left out.
        let processes = pids.into_iter().filter_map(|pid| self.process(pid));
        Ok(ProcessSnapshot::new(
            Duration::from_micros(u64::try_from(now.as_micros()).unwrap_or(u64::MAX)),
            TICKS_PER_SECOND,
            self.cpu_count,
            processes,
        ))
    }

    fn proportional_memory(&self, pid: u32) -> Option<u64> {
        let usage = pidrusage::<RUsageInfoV2>(i32::try_from(pid).ok()?).ok()?;
        Some(usage.ri_phys_footprint).filter(|bytes| *bytes > 0)
    }

    fn own_pid(&self) -> u32 {
        self.own_pid
    }
}

/// Seconds and microseconds as microseconds.
fn micros(seconds: u64, micros: u64) -> u64 {
    seconds
        .saturating_mul(TICKS_PER_SECOND)
        .saturating_add(micros)
}

/// A C string of a fixed array, up to its first NUL.
fn text(chars: &[c_char]) -> String {
    let bytes: Vec<u8> = chars
        .iter()
        .map(|c| c.to_ne_bytes()[0])
        .take_while(|byte| *byte != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The frequency of Mach absolute time (`sysctl hw.tbfrequency`: 24 MHz on Apple Silicon, 1 GHz
/// on Intel, where a unit is a nanosecond); the architecture's usual one when it cannot be read.
fn timebase_hz() -> u64 {
    let read = Command::new("/usr/sbin/sysctl")
        .args(["-n", "hw.tbfrequency"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| {
            String::from_utf8_lossy(&output.stdout)
                .trim()
                .parse::<u64>()
                .ok()
        })
        .filter(|hz| *hz > 0);
    read.unwrap_or(if cfg!(target_arch = "aarch64") {
        24_000_000
    } else {
        1_000_000_000
    })
}
