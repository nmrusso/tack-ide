use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::domain::model::process_snapshot::ProcessSnapshot;
use crate::domain::services::process_stats::ProcessStats;
use crate::domain::types::resource_error::ResourceError;
use crate::infrastructure::mappers::proc_stat_line::{
    cpu_count, process_info, proportional_set_size, uptime_millis,
};

/// `ProcessStats` on Linux's `/proc` (or a folder laid out like it, for tests): every
/// `<pid>/stat`, `uptime`, the `cpuN` lines of `stat` (the online CPUs, capped by the CPUs the
/// app may use), and `<pid>/smaps_rollup` for PSS.
pub(crate) struct ProcFsProcessStats {
    root: PathBuf,
    own_pid: u32,
    page_size: u64,
    ticks_per_second: u64,
    /// How many CPUs the app's processes may use (its CPU affinity and cgroup quota), when known.
    allowed_cpus: Option<u32>,
}

impl ProcFsProcessStats {
    /// The live `/proc`, this process, the system's page size and clock tick rate, and the CPUs
    /// this process may use (read once: `available_parallelism` honors the CPU affinity and a
    /// cgroup quota, and the app's processes inherit both). Windows has no `/proc` either: there
    /// every snapshot fails as unreadable until it has an adapter of its own.
    #[cfg(not(target_os = "macos"))]
    pub(crate) fn system() -> Self {
        let allowed_cpus = std::thread::available_parallelism()
            .ok()
            .map(|count| u32::try_from(count.get()).unwrap_or(u32::MAX));
        #[cfg(unix)]
        let (page_size, ticks_per_second) = (
            system_value(nix::unistd::SysconfVar::PAGE_SIZE).unwrap_or(4096),
            system_value(nix::unistd::SysconfVar::CLK_TCK).unwrap_or(100),
        );
        #[cfg(not(unix))]
        let (page_size, ticks_per_second) = (4096, 100);
        Self::at(
            PathBuf::from("/proc"),
            std::process::id(),
            page_size,
            ticks_per_second,
            allowed_cpus,
        )
    }

    pub(crate) fn at(
        root: PathBuf,
        own_pid: u32,
        page_size: u64,
        ticks_per_second: u64,
        allowed_cpus: Option<u32>,
    ) -> Self {
        Self {
            root,
            own_pid,
            page_size,
            ticks_per_second,
            allowed_cpus: allowed_cpus.filter(|count| *count > 0),
        }
    }

    /// The online CPUs (`cpuN` lines of `stat`, else the allowed ones, else 1), no more than the
    /// allowed ones.
    fn cpu_count(&self) -> u32 {
        let online = self.read("stat").map_or(0, |stat| cpu_count(&stat));
        let online = if online > 0 {
            online
        } else {
            self.allowed_cpus.unwrap_or(1)
        };
        self.allowed_cpus
            .map_or(online, |allowed| online.min(allowed))
    }

    fn read(&self, path: &str) -> Option<String> {
        fs::read_to_string(self.root.join(path)).ok()
    }

    /// `path`'s text; a read that fails is `Unreadable`, with the I/O error as its cause.
    fn read_required(&self, path: &str) -> Result<String, ResourceError> {
        let path = self.root.join(path);
        fs::read_to_string(&path).map_err(|error| unreadable(&path, error))
    }
}

fn unreadable(path: &Path, source: io::Error) -> ResourceError {
    ResourceError::Unreadable {
        path: path.display().to_string(),
        source,
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn system_value(variable: nix::unistd::SysconfVar) -> Option<u64> {
    let value = nix::unistd::sysconf(variable).ok()??;
    u64::try_from(value).ok().filter(|value| *value > 0)
}

impl ProcessStats for ProcFsProcessStats {
    fn snapshot(&self) -> Result<ProcessSnapshot, ResourceError> {
        let uptime = uptime_millis(&self.read_required("uptime")?)
            .ok_or_else(|| ResourceError::Unavailable("uptime unreadable".to_owned()))?;
        let cpus = self.cpu_count();
        let entries = fs::read_dir(&self.root).map_err(|error| unreadable(&self.root, error))?;
        let processes = entries
            .filter_map(Result::ok)
            .filter_map(|entry| entry.file_name().to_str()?.parse::<u32>().ok())
            .filter_map(|pid| {
                // Gone since it was listed: left out.
                let line = self.read(&format!("{pid}/stat"))?;
                process_info(&line, self.page_size)
            });
        Ok(ProcessSnapshot::new(
            Duration::from_millis(uptime),
            self.ticks_per_second,
            cpus,
            processes,
        ))
    }

    fn proportional_memory(&self, pid: u32) -> Option<u64> {
        proportional_set_size(&self.read(&format!("{pid}/smaps_rollup"))?)
    }

    fn own_pid(&self) -> u32 {
        self.own_pid
    }
}
