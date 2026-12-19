//! What the system's process table says about a process the app did not necessarily start: the
//! members of a process session, whether a process still runs, the folder it works in.
//!
//! Linux reads `/proc`; macOS asks the kernel through `libproc` (`proc_listpids`, `proc_pidinfo`)
//! and `getsid`; Windows reads Toolhelp's snapshot through `sysinfo` (no sessions there: a
//! session is its leader and what it started). A zombie (exited, not reaped yet) does not run: it
//! holds nothing any more.

use std::path::PathBuf;

/// The processes of the process session `session` (the pid of its leader) that still run.
/// Empty when none does, or when the table cannot be read.
pub fn session_members(session: u32) -> Vec<u32> {
    platform::session_members(session)
}

/// Whether process `pid` exists and is not a zombie.
pub fn is_running(pid: u32) -> bool {
    platform::is_running(pid)
}

/// Whether process `pid` is exiting and not gone yet. On macOS a session leader's exit waits
/// until its terminal's output is read (the terminal is drained, then revoked): a process that
/// exits while its output waits for a reader is seen here. Always `false` on Linux, where an
/// exit waits for nobody.
pub fn is_exiting(pid: u32) -> bool {
    platform::is_exiting(pid)
}

/// The folder process `pid` works in now; `None` when it is gone or cannot be read.
pub fn current_directory(pid: u32) -> Option<PathBuf> {
    platform::current_directory(pid)
}

/// The user process `pid` runs as, as a SID (`S-1-5-21-…`); `None` when it is gone or cannot be
/// read. Windows only: on Unix a peer's uid comes with its connection.
#[cfg(windows)]
pub fn user(pid: u32) -> Option<String> {
    platform::user(pid)
}

#[cfg(target_os = "linux")]
mod platform {
    use std::path::PathBuf;

    pub(super) fn session_members(session: u32) -> Vec<u32> {
        let Ok(entries) = std::fs::read_dir("/proc") else {
            return Vec::new();
        };
        entries
            .filter_map(Result::ok)
            .filter_map(|entry| entry.file_name().to_str()?.parse::<u32>().ok())
            .filter(|pid| {
                stat(*pid).is_some_and(|stat| stat.session == Some(session) && stat.is_running())
            })
            .collect()
    }

    pub(super) fn is_running(pid: u32) -> bool {
        stat(pid).is_some_and(|stat| stat.is_running())
    }

    pub(super) fn is_exiting(_pid: u32) -> bool {
        false
    }

    pub(super) fn current_directory(pid: u32) -> Option<PathBuf> {
        std::fs::read_link(format!("/proc/{pid}/cwd")).ok()
    }

    /// What `/proc/<pid>/stat` says: `pid (comm) state ppid pgrp session …`; `comm` may hold
    /// spaces and parentheses, so fields are read after the last `)`.
    struct Stat {
        state: Option<String>,
        session: Option<u32>,
    }

    impl Stat {
        fn is_running(&self) -> bool {
            !matches!(self.state.as_deref(), Some("Z" | "X") | None)
        }
    }

    fn stat(pid: u32) -> Option<Stat> {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let (_, fields) = stat.rsplit_once(')')?;
        let mut fields = fields.split_whitespace();
        let state = fields.next().map(str::to_owned);
        let session = fields.nth(2).and_then(|sid| sid.parse().ok());
        Some(Stat { state, session })
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::path::PathBuf;

    use libproc::proc_pid::{PIDInfo, PidInfoFlavor, kproc_info, pidinfo};
    use libproc::processes::{ProcFilter, pids_by_type};
    use rustix::process::{Pid, getsid};

    /// A zombie's state (`SZOMB` of `<sys/proc.h>`).
    const ZOMBIE: i32 = 5;
    /// `P_WEXIT` of `<sys/proc.h>`: working on exiting (`ps` shows it as `E`).
    const EXITING: i32 = 0x0000_2000;

    pub(super) fn session_members(session: u32) -> Vec<u32> {
        let Some(session) = pid(session) else {
            return Vec::new();
        };
        let Ok(pids) = pids_by_type(ProcFilter::All) else {
            return Vec::new();
        };
        pids.into_iter()
            .filter(|member| {
                pid(*member).is_some_and(|member| getsid(Some(member)) == Ok(session))
                    && is_running(*member)
            })
            .collect()
    }

    pub(super) fn is_running(pid: u32) -> bool {
        i32::try_from(pid)
            .ok()
            .and_then(|pid| kproc_info(pid).ok())
            .is_some_and(|info| info.status != ZOMBIE)
    }

    pub(super) fn is_exiting(pid: u32) -> bool {
        i32::try_from(pid)
            .ok()
            .and_then(|pid| kproc_info(pid).ok())
            .is_some_and(|info| info.status != ZOMBIE && info.flags & EXITING != 0)
    }

    pub(super) fn current_directory(pid: u32) -> Option<PathBuf> {
        let info = pidinfo::<VnodePathInfo>(i32::try_from(pid).ok()?, 0).ok()?;
        let path = &info.current_directory;
        let end = path.iter().position(|byte| *byte == 0)?;
        Some(PathBuf::from(OsStr::from_bytes(&path[..end]))).filter(|path| path.is_absolute())
    }

    fn pid(pid: u32) -> Option<Pid> {
        Pid::from_raw(i32::try_from(pid).ok()?)
    }

    /// `struct proc_vnodepathinfo` of `<sys/proc_info.h>` (`PROC_PIDVNODEPATHINFO`): the current
    /// and root folders, each a `struct vnode_info` (152 bytes) and a path (`MAXPATHLEN`). Only
    /// the current folder's path is read; `libproc` does not name the type.
    #[repr(C)]
    struct VnodePathInfo {
        current_directory_vnode: [u8; 152],
        current_directory: [u8; 1024],
        root_directory: [u8; 152 + 1024],
    }

    impl PIDInfo for VnodePathInfo {
        fn flavor() -> PidInfoFlavor {
            PidInfoFlavor::VNodePathInfo
        }
    }
}

/// Elsewhere the table is not read: a session's leader stands for its members while it runs.
#[cfg(all(unix, not(any(target_os = "linux", target_os = "macos"))))]
mod platform {
    use std::path::PathBuf;

    pub(super) fn session_members(session: u32) -> Vec<u32> {
        if is_running(session) {
            vec![session]
        } else {
            Vec::new()
        }
    }

    pub(super) fn is_running(pid: u32) -> bool {
        i32::try_from(pid)
            .ok()
            .and_then(rustix::process::Pid::from_raw)
            .is_some_and(|pid| rustix::process::test_kill_process(pid).is_ok())
    }

    pub(super) fn is_exiting(_pid: u32) -> bool {
        false
    }

    pub(super) fn current_directory(_pid: u32) -> Option<PathBuf> {
        None
    }
}

/// Windows: Toolhelp's snapshot of the running processes, and each process's own block for its
/// folder and its user, through `sysinfo`. Windows has no process sessions: a session's members
/// are its leader and the processes it started, and theirs (by parent pid, a child never older
/// than its parent, so a pid reused since is not taken for a child). An exited process is not in
/// the snapshot, even while a handle keeps its pid reserved.
#[cfg(windows)]
mod platform {
    use std::collections::HashMap;
    use std::fmt::Write as _;
    use std::path::PathBuf;

    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

    pub(super) fn session_members(session: u32) -> Vec<u32> {
        let Some(system) = snapshot(ProcessesToUpdate::All, ProcessRefreshKind::nothing()) else {
            return Vec::new();
        };
        let processes = system.processes();
        let mut children: HashMap<Pid, Vec<Pid>> = HashMap::new();
        for (pid, process) in processes {
            if let Some(parent) = process.parent()
                && let Some(parent_process) = processes.get(&parent)
                && process.start_time() >= parent_process.start_time()
                && *pid != parent
            {
                children.entry(parent).or_default().push(*pid);
            }
        }
        let leader = Pid::from_u32(session);
        if !processes.contains_key(&leader) {
            return Vec::new();
        }
        let mut members = vec![leader];
        let mut next = 0;
        while let Some(pid) = members.get(next).copied() {
            next += 1;
            for child in children.get(&pid).into_iter().flatten() {
                if !members.contains(child) {
                    members.push(*child);
                }
            }
        }
        members.into_iter().map(Pid::as_u32).collect()
    }

    pub(super) fn is_running(pid: u32) -> bool {
        let pid = Pid::from_u32(pid);
        snapshot(
            ProcessesToUpdate::Some(&[pid]),
            ProcessRefreshKind::nothing(),
        )
        .is_some_and(|system| system.process(pid).is_some())
    }

    pub(super) fn is_exiting(_pid: u32) -> bool {
        false
    }

    pub(super) fn current_directory(pid: u32) -> Option<PathBuf> {
        let pid = Pid::from_u32(pid);
        let system = snapshot(
            ProcessesToUpdate::Some(&[pid]),
            ProcessRefreshKind::nothing().with_cwd(UpdateKind::Always),
        )?;
        system
            .process(pid)?
            .cwd()
            .filter(|folder| folder.is_absolute())
            .map(PathBuf::from)
    }

    /// The user (SID, `S-1-5-21-…`) process `pid` runs as.
    pub(super) fn user(pid: u32) -> Option<String> {
        let pid = Pid::from_u32(pid);
        let system = snapshot(
            ProcessesToUpdate::Some(&[pid]),
            ProcessRefreshKind::nothing().with_user(UpdateKind::Always),
        )?;
        let user = system.process(pid)?.user_id()?;
        let mut sid = String::new();
        write!(sid, "{}", &**user).ok().map(|()| sid)
    }

    fn snapshot(processes: ProcessesToUpdate<'_>, kind: ProcessRefreshKind) -> Option<System> {
        let mut system = System::new()
            .inspect_err(|error| tracing::warn!(%error, "the process table cannot be read"))
            .ok()?;
        system.refresh_processes_specifics(processes, true, kind);
        Some(system)
    }
}
