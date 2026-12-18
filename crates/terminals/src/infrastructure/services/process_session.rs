use std::time::{Duration, Instant};

use nix::errno::Errno;
use nix::sys::signal::Signal;
use nix::unistd::Pid;

/// The process session a PTY child leads (the child calls `setsid`, so its pid is the session
/// id): the shell plus everything it started, including background jobs that job control put
/// in their own process groups.
///
/// **PID reuse.** Signals go only to members found alive right before sending, never to the
/// leader's pid blindly. Callers must only use a session while its leader is not yet reaped
/// (alive or a zombie): until then the kernel cannot hand the pid out again. The PTY host
/// guarantees it by waiting for the leader without reaping (`wait_for_leader_exit`), ending
/// the session, and only then reaping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ProcessSession {
    leader: i32,
}

impl ProcessSession {
    const POLL: Duration = Duration::from_millis(20);

    pub(crate) fn led_by(pid: u32) -> Option<Self> {
        i32::try_from(pid)
            .ok()
            .filter(|pid| *pid > 1)
            .map(|leader| Self { leader })
    }

    /// The leader's pid (= the process session's id).
    pub(crate) fn leader_pid(&self) -> u32 {
        // `led_by` only accepts pids above 1.
        self.leader.unsigned_abs()
    }

    /// The folder the leader works in now (`/proc/<pid>/cwd`); `None` where there is no
    /// `/proc` or it cannot be read. Only while the leader is not reaped (see the type's docs).
    pub(crate) fn current_directory(&self) -> Option<std::path::PathBuf> {
        std::fs::read_link(format!("/proc/{}/cwd", self.leader)).ok()
    }

    /// Blocks until the leader (a child of this process) has exited, **without reaping it**:
    /// it stays a zombie, so its pid (= the session id) cannot be reused while the session is
    /// ended. Whoever owns the child reaps it afterwards. `false` when that is not possible
    /// (then the caller must reap first and not signal the session afterwards).
    pub(crate) fn wait_for_leader_exit(&self) -> bool {
        // The portable `waitid`: `nix` has it on Linux only.
        use rustix::io::Errno as WaitErrno;
        use rustix::process::{Pid as WaitPid, WaitId, WaitIdOptions, waitid};
        let Some(leader) = WaitPid::from_raw(self.leader) else {
            return false;
        };
        let flags = WaitIdOptions::EXITED | WaitIdOptions::NOWAIT;
        loop {
            match waitid(WaitId::Pid(leader), flags) {
                // Interrupted by a signal: wait again.
                Err(WaitErrno::INTR) => {}
                Ok(_) => return true,
                Err(error) => {
                    tracing::warn!(%error, leader = self.leader, "cannot wait for the pty child");
                    return false;
                }
            }
        }
    }

    /// Hang-up to every member (shells forward it to their jobs and exit); after `grace`, a
    /// `SIGKILL` to the members still alive. Blocks until all are gone or the grace ran out.
    pub(crate) fn terminate(&self, grace: Duration) {
        Self::terminate_all(&[*self], grace);
    }

    /// `terminate` for several sessions at once, sharing one grace period.
    pub(crate) fn terminate_all(sessions: &[Self], grace: Duration) {
        for session in sessions {
            session.signal_members(Signal::SIGHUP);
            // Stopped jobs only act on the hang-up once continued.
            session.signal_members(Signal::SIGCONT);
        }
        if !Self::wait_until_gone(sessions, grace) {
            for session in sessions {
                session.signal_members(Signal::SIGKILL);
            }
            // SIGKILL is not instantaneous: wait (bounded) until the kernel has ended them.
            Self::wait_until_gone(sessions, grace);
        }
    }

    /// Whether every member is gone before `grace` runs out.
    fn wait_until_gone(sessions: &[Self], grace: Duration) -> bool {
        let deadline = Instant::now() + grace;
        loop {
            if !sessions.iter().any(Self::has_live_members) {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(Self::POLL);
        }
    }

    fn has_live_members(&self) -> bool {
        !self.members().is_empty()
    }

    #[cfg(target_os = "linux")]
    fn signal_members(&self, signal: Signal) {
        for member in self.members() {
            log_failure(
                nix::sys::signal::kill(Pid::from_raw(member), signal),
                member,
                signal,
            );
        }
    }

    /// Without `/proc` the members are unknown: the leader's process group stands for them.
    #[cfg(not(target_os = "linux"))]
    fn signal_members(&self, signal: Signal) {
        for member in self.members() {
            log_failure(
                nix::sys::signal::killpg(Pid::from_raw(member), signal),
                member,
                signal,
            );
        }
    }

    /// Live (non-zombie) processes of this session.
    #[cfg(target_os = "linux")]
    fn members(&self) -> Vec<i32> {
        let Ok(entries) = std::fs::read_dir("/proc") else {
            return Vec::new();
        };
        entries
            .filter_map(Result::ok)
            .filter_map(|entry| entry.file_name().to_str()?.parse::<i32>().ok())
            .filter(|pid| self.is_live_member(*pid))
            .collect()
    }

    #[cfg(not(target_os = "linux"))]
    fn members(&self) -> Vec<i32> {
        match nix::sys::signal::killpg(Pid::from_raw(self.leader), None) {
            Ok(()) => vec![self.leader],
            Err(_) => Vec::new(),
        }
    }

    /// `/proc/<pid>/stat`: `pid (comm) state ppid pgrp session …`; `comm` may hold spaces and
    /// parentheses, so fields are read after the last `)`.
    #[cfg(target_os = "linux")]
    fn is_live_member(&self, pid: i32) -> bool {
        let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
            return false;
        };
        let Some((_, fields)) = stat.rsplit_once(')') else {
            return false;
        };
        let mut fields = fields.split_whitespace();
        let state = fields.next();
        let session = fields.nth(2).and_then(|sid| sid.parse::<i32>().ok());
        session == Some(self.leader) && !matches!(state, Some("Z" | "X"))
    }
}

fn log_failure(result: nix::Result<()>, pid: i32, signal: Signal) {
    match result {
        Ok(()) | Err(Errno::ESRCH) => {}
        Err(error) => tracing::warn!(%error, pid, ?signal, "cannot signal a pty process"),
    }
}
