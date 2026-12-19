use std::io;
use std::os::unix::process::CommandExt;
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, ExitStatus};

use nix::errno::Errno;
use nix::sys::signal::{Signal, kill, killpg};
use nix::unistd::Pid;
use rustix::io::Errno as WaitErrno;
use rustix::process::{Pid as WaitPid, WaitId, WaitIdOptions, waitid};

/// A child that leads its own process group: it and everything it starts (a shell, an MCP
/// server, `tsserver`) can be ended together.
///
/// **PID reuse.** The group is only signalled while its leader is not reaped (alive or a
/// zombie): until then the kernel cannot hand its pid, the group id, out again. So the leader's
/// exit is observed without reaping it ([`leader_exited`](Self::leader_exited),
/// [`wait_for_leader_exit`](Self::wait_for_leader_exit)), and once it is reaped
/// [`kill_group`](Self::kill_group) does nothing.
///
/// Dropped unreaped, it kills its group and reaps the leader: no child is left running, or as a
/// zombie, with nobody following it.
#[derive(Debug)]
pub struct ProcessGroupChild {
    child: Child,
    reaped: bool,
}

impl ProcessGroupChild {
    /// Starts `command` as the leader of a new process group.
    ///
    /// # Errors
    ///
    /// The error of [`Command::spawn`] (`ErrorKind::NotFound`: no such program).
    pub fn spawn(command: &mut Command) -> io::Result<Self> {
        command.process_group(0).spawn().map(Self::started)
    }

    /// Starts `command`, which calls `setsid` itself before anything else (the `setsid`
    /// program), as the leader of a new session: its own process group too, and no controlling
    /// terminal. It is not put in a group first: a group leader cannot start a session.
    ///
    /// # Errors
    ///
    /// The error of [`Command::spawn`].
    pub(crate) fn spawn_session_leader(command: &mut Command) -> io::Result<Self> {
        command.spawn().map(Self::started)
    }

    fn started(child: Child) -> Self {
        Self {
            child,
            reaped: false,
        }
    }

    /// The leader's pid, which is also the group id.
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    pub fn take_stdin(&mut self) -> Option<ChildStdin> {
        self.child.stdin.take()
    }

    pub fn take_stdout(&mut self) -> Option<ChildStdout> {
        self.child.stdout.take()
    }

    pub fn take_stderr(&mut self) -> Option<ChildStderr> {
        self.child.stderr.take()
    }

    /// Whether the leader exited, without waiting and without reaping it.
    pub fn leader_exited(&self) -> bool {
        if self.reaped {
            return true;
        }
        let Some(leader) = self.waitable_leader() else {
            return true;
        };
        let flags = WaitIdOptions::EXITED | WaitIdOptions::NOWAIT | WaitIdOptions::NOHANG;
        match waitid(WaitId::Pid(leader), flags) {
            Ok(None) | Err(WaitErrno::INTR) => false,
            Ok(Some(_)) | Err(_) => true,
        }
    }

    /// Blocks until the leader exited, without reaping it. `false` when that cannot be known
    /// (then reap it with [`reap`](Self::reap); the group can no longer be signalled).
    pub fn wait_for_leader_exit(&self) -> bool {
        if self.reaped {
            return true;
        }
        let Some(leader) = self.waitable_leader() else {
            return false;
        };
        let flags = WaitIdOptions::EXITED | WaitIdOptions::NOWAIT;
        loop {
            match waitid(WaitId::Pid(leader), flags) {
                // Interrupted by a signal: wait again.
                Err(WaitErrno::INTR) => {}
                Ok(_) => return true,
                Err(error) => {
                    tracing::warn!(%error, %leader, "cannot wait for a process group leader");
                    return false;
                }
            }
        }
    }

    /// `SIGKILL` to every member of the group still alive. Nothing once the leader is reaped.
    ///
    /// Takes `&self`: a thread blocked in [`wait_for_leader_exit`](Self::wait_for_leader_exit)
    /// shares the child with the one that ends it. Reaping needs `&mut self`, so the leader
    /// cannot be reaped (and its pid reused) while the group is signalled.
    pub fn kill_group(&self) {
        if self.reaped {
            return;
        }
        let Some(leader) = self.leader() else {
            tracing::warn!(
                pid = self.child.id(),
                "cannot signal a process with this pid"
            );
            return;
        };
        match killpg(leader, Signal::SIGKILL) {
            Ok(()) => {}
            // No such group: a session leader that has not called `setsid` yet. Not reaped, so
            // its pid is still its own.
            Err(Errno::ESRCH) => {
                let _ = kill(leader, Signal::SIGKILL);
            }
            Err(error) => {
                tracing::warn!(%error, group = %leader, "cannot kill a process group");
                // At least the leader (not reaped, so its pid is still its own).
                let _ = kill(leader, Signal::SIGKILL);
            }
        }
    }

    /// Waits for the leader and reaps it, leaving the rest of its group alone.
    ///
    /// # Errors
    ///
    /// The error of [`Child::wait`].
    pub fn reap(&mut self) -> io::Result<ExitStatus> {
        let status = self.child.wait();
        self.reaped = true;
        status
    }

    /// Kills the whole group, then reaps the leader.
    ///
    /// # Errors
    ///
    /// The error of [`Child::wait`].
    pub fn end(&mut self) -> io::Result<ExitStatus> {
        self.kill_group();
        self.reap()
    }

    /// The leader's pid; `None` if it does not fit a `pid_t` or would name init or every process.
    fn leader(&self) -> Option<Pid> {
        i32::try_from(self.child.id())
            .ok()
            .filter(|pid| *pid > 1)
            .map(Pid::from_raw)
    }

    /// The leader's pid as `waitid` takes it (the portable `waitid`: `nix` has it on Linux only).
    fn waitable_leader(&self) -> Option<WaitPid> {
        self.leader()
            .and_then(|leader| WaitPid::from_raw(leader.as_raw()))
    }
}

impl Drop for ProcessGroupChild {
    fn drop(&mut self) {
        if !self.reaped {
            let _ = self.end();
        }
    }
}
