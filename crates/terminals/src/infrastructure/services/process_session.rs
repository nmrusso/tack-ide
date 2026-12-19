use std::time::Duration;
#[cfg(unix)]
use std::time::Instant;

#[cfg(unix)]
use nix::errno::Errno;
#[cfg(unix)]
use nix::sys::signal::Signal;
#[cfg(unix)]
use nix::unistd::Pid;
use process::process_table;
// The portable `waitid`: `nix` has it on Linux only.
#[cfg(unix)]
use rustix::io::Errno as WaitErrno;
#[cfg(unix)]
use rustix::process::{Pid as WaitPid, WaitId, WaitIdOptions, waitid};

/// The process session a PTY child leads (the child calls `setsid`, so its pid is the session
/// id): the shell plus everything it started, including background jobs that job control put
/// in their own process groups.
///
/// **PID reuse.** Signals go only to members found alive right before sending, never to the
/// leader's pid blindly. Callers must only use a session while its leader is not yet reaped
/// (alive or a zombie): until then the kernel cannot hand the pid out again. The PTY host
/// guarantees it by waiting for the leader without reaping (`wait_for_leader_exit`), ending
/// the session, and only then reaping.
#[cfg(unix)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProcessSession {
    leader: i32,
}

#[cfg(unix)]
impl ProcessSession {
    const POLL: Duration = Duration::from_millis(20);
    /// How often a leader's exit is looked for where it may wait for its output (macOS).
    const EXIT_POLL: Duration = Duration::from_millis(20);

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

    /// The folder the leader works in now (the process table's); `None` when it cannot be
    /// read. Only while the leader is not reaped (see the type's docs).
    pub(crate) fn current_directory(&self) -> Option<std::path::PathBuf> {
        process_table::current_directory(self.leader_pid())
    }

    /// Blocks until the leader (a child of this process) has exited, **without reaping it**:
    /// it stays a zombie, so its pid (= the session id) cannot be reused while the session is
    /// ended. Whoever owns the child reaps it afterwards. `false` when that is not possible
    /// (then the caller must reap first and not signal the session afterwards).
    ///
    /// `exiting` runs once if the leader is seen exiting before it is gone: on macOS its exit
    /// waits until its terminal's output is read, so whoever holds that output back must let
    /// it go (on Linux an exit waits for nobody, and it never runs).
    pub(crate) fn wait_for_leader_exit(&self, exiting: impl FnMut()) -> bool {
        let Some(leader) = WaitPid::from_raw(self.leader) else {
            return false;
        };
        if cfg!(target_os = "macos") {
            self.poll_leader_exit(leader, exiting)
        } else {
            self.block_until_leader_exit(leader)
        }
    }

    fn block_until_leader_exit(&self, leader: WaitPid) -> bool {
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

    /// Polls the leader's exit, telling `exiting` once it is seen on its way out.
    fn poll_leader_exit(&self, leader: WaitPid, mut exiting: impl FnMut()) -> bool {
        let flags = WaitIdOptions::EXITED | WaitIdOptions::NOWAIT | WaitIdOptions::NOHANG;
        let mut told = false;
        loop {
            match waitid(WaitId::Pid(leader), flags) {
                Ok(Some(_)) => return true,
                Ok(None) | Err(WaitErrno::INTR) => {}
                Err(error) => {
                    tracing::warn!(%error, leader = self.leader, "cannot wait for the pty child");
                    return false;
                }
            }
            if !told && process_table::is_exiting(self.leader_pid()) {
                told = true;
                exiting();
            }
            std::thread::sleep(Self::EXIT_POLL);
        }
    }

    /// Hang-up to every member (shells forward it to their jobs and exit); after `grace`, a
    /// `SIGKILL` to the members still alive. Blocks until all are gone or the grace ran out.
    pub(crate) fn terminate(&self, grace: Duration) {
        Self::terminate_all(std::slice::from_ref(self), grace);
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

    fn signal_members(&self, signal: Signal) {
        for member in self.members() {
            log_failure(
                nix::sys::signal::kill(Pid::from_raw(member), signal),
                member,
                signal,
            );
        }
    }

    /// Live (non-zombie) processes of this session.
    fn members(&self) -> Vec<i32> {
        process_table::session_members(self.leader_pid())
            .into_iter()
            .filter_map(|member| i32::try_from(member).ok())
            .collect()
    }
}

#[cfg(unix)]
fn log_failure(result: nix::Result<()>, pid: i32, signal: Signal) {
    match result {
        Ok(()) | Err(Errno::ESRCH) => {}
        Err(error) => tracing::warn!(%error, pid, ?signal, "cannot signal a pty process"),
    }
}

/// The processes of a PTY child on Windows, which has no process sessions: the child and what it
/// starts, in a job object of its own (`process::ProcessJob`), put there right after it started.
/// Ending it ends the job, at once (Windows has no hang-up to send). Windows does not reuse a pid
/// while the child's handle is open, which its owner holds until it waited for it.
#[cfg(windows)]
#[derive(Debug, Clone)]
pub(crate) struct ProcessSession {
    leader: u32,
    job: std::sync::Arc<process::ProcessJob>,
}

#[cfg(windows)]
impl ProcessSession {
    const POLL: Duration = Duration::from_millis(20);

    /// The session of `child`, put in a job of its own; `None` without a pid or a job (then only
    /// the child is ended, by whoever owns it).
    pub(crate) fn of_child(child: &(dyn portable_pty::Child + Send + Sync)) -> Option<Self> {
        let leader = child.process_id().filter(|pid| *pid > 0)?;
        let handle = child.as_raw_handle()?;
        let job = process::ProcessJob::new()
            .and_then(|job| job.assign(handle).map(|()| job))
            .inspect_err(|error| {
                tracing::warn!(%error, leader, "a pty child is not in a job: what it starts may outlive it");
            })
            .ok()?;
        Some(Self {
            leader,
            job: std::sync::Arc::new(job),
        })
    }

    /// The child's pid.
    pub(crate) fn leader_pid(&self) -> u32 {
        self.leader
    }

    /// The folder the child works in now (the process table's); `None` when it cannot be read.
    pub(crate) fn current_directory(&self) -> Option<std::path::PathBuf> {
        process_table::current_directory(self.leader)
    }

    /// Whether the child exited, waited for without reaping it: Windows has no reaping (the
    /// child's handle keeps its pid), so `false`, and whoever owns the child waits for it and
    /// ends the session afterwards.
    #[expect(clippy::unused_self, reason = "the same signature as on Unix")]
    pub(crate) fn wait_for_leader_exit(&self, _exiting: impl FnMut()) -> bool {
        false
    }

    /// Ends the child and the processes it started, at once (Windows has no hang-up to send),
    /// and waits (at most `grace`) until they are gone.
    pub(crate) fn terminate(&self, grace: Duration) {
        Self::terminate_all(std::slice::from_ref(self), grace);
    }

    /// `terminate` for several sessions at once, sharing one grace period.
    pub(crate) fn terminate_all(sessions: &[Self], grace: Duration) {
        let mut members = Vec::new();
        for session in sessions {
            members.extend(session.job.members());
            session.job.terminate();
        }
        let deadline = std::time::Instant::now() + grace;
        while members.iter().any(|pid| process_table::is_running(*pid))
            && std::time::Instant::now() < deadline
        {
            std::thread::sleep(Self::POLL);
        }
    }
}
