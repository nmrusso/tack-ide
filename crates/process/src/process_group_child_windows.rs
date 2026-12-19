use std::io;
use std::os::windows::process::CommandExt;
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, ExitStatus};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::process_job::ProcessJob;

/// How often [`ProcessGroupChild::wait_for_leader_exit`] looks whether the leader exited.
const EXIT_POLL: Duration = Duration::from_millis(20);

/// `CREATE_NO_WINDOW` (`<processthreadsapi.h>`): a console program gets a console without a
/// window. The app is a window program: without it, every console program it starts (git, gh,
/// a language server, a CLI) would open a console window, for as long as it runs.
pub(crate) const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// A child the app ends with what it started (the Unix contract of this type).
///
/// On Windows there are no process groups: the child is put in a job object of its own
/// ([`ProcessJob`]) right after it starts, and what it starts is in the job too. Ending the
/// "group" ends the job; reaping the child lets the job's other processes go on, as on Unix.
/// It runs without a console window (`CREATE_NO_WINDOW`). Windows has no zombies and the
/// child's handle keeps its pid from being reused, so its exit can be looked at freely.
///
/// Dropped unreaped, it ends the child and what it started, and reaps it.
#[derive(Debug)]
pub struct ProcessGroupChild {
    /// Behind a lock: its exit is looked at (`try_wait`, which needs `&mut`) from `&self`.
    child: Mutex<Child>,
    /// The child and what it starts; `None` when the job could not be made (only the child is
    /// ended then).
    job: Option<ProcessJob>,
    /// Its pid, read once (the child is locked while another thread looks at its exit).
    pid: u32,
    reaped: bool,
}

impl ProcessGroupChild {
    /// Starts `command`.
    ///
    /// # Errors
    ///
    /// The error of [`Command::spawn`] (`ErrorKind::NotFound`: no such program).
    pub fn spawn(command: &mut Command) -> io::Result<Self> {
        command
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map(Self::started)
    }

    /// Starts `command`: without a console window it shares no console with the app, which is
    /// what a session of its own gives on Unix.
    ///
    /// # Errors
    ///
    /// The error of [`Command::spawn`].
    pub(crate) fn spawn_session_leader(command: &mut Command) -> io::Result<Self> {
        Self::spawn(command)
    }

    fn started(child: Child) -> Self {
        let job = ProcessJob::of_child(&child)
            .inspect_err(|error| {
                tracing::warn!(%error, pid = child.id(), "a child process is not in a job: what it starts may outlive it");
            })
            .ok();
        Self {
            pid: child.id(),
            child: Mutex::new(child),
            job,
            reaped: false,
        }
    }

    /// The child's pid.
    pub fn id(&self) -> u32 {
        self.pid
    }

    pub fn take_stdin(&mut self) -> Option<ChildStdin> {
        self.child_mut().stdin.take()
    }

    pub fn take_stdout(&mut self) -> Option<ChildStdout> {
        self.child_mut().stdout.take()
    }

    pub fn take_stderr(&mut self) -> Option<ChildStderr> {
        self.child_mut().stderr.take()
    }

    /// Whether the child exited, without waiting.
    pub fn leader_exited(&self) -> bool {
        self.reaped || !matches!(self.lock().try_wait(), Ok(None))
    }

    /// Blocks until the child exited. `false` when that cannot be known.
    pub fn wait_for_leader_exit(&self) -> bool {
        if self.reaped {
            return true;
        }
        loop {
            let exited = self.lock().try_wait();
            match exited {
                Ok(Some(_)) => return true,
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(%error, pid = self.pid, "cannot wait for a child process");
                    return false;
                }
            }
            std::thread::sleep(EXIT_POLL);
        }
    }

    /// Ends the child and everything it started (its job). Nothing once reaped.
    pub fn kill_group(&self) {
        if self.reaped {
            return;
        }
        // The child first, so its status says it was ended (`TerminateProcess` with 1); the job
        // then ends what it started.
        let killed = self.lock().kill();
        if let Err(error) = killed {
            tracing::warn!(%error, pid = self.pid, "cannot end a child process");
        }
        if let Some(job) = &self.job {
            job.terminate();
        }
    }

    /// Waits for the child and reaps it; what it started and still runs is let go (its job
    /// released), as a process group is left alone on Unix.
    ///
    /// # Errors
    ///
    /// The error of [`Child::wait`].
    pub fn reap(&mut self) -> io::Result<ExitStatus> {
        let status = self.child_mut().wait();
        self.reaped = true;
        if let Some(job) = &self.job {
            job.release();
        }
        status
    }

    /// Ends the child, then reaps it.
    ///
    /// # Errors
    ///
    /// The error of [`Child::wait`].
    pub fn end(&mut self) -> io::Result<ExitStatus> {
        self.kill_group();
        self.reap()
    }

    fn lock(&self) -> MutexGuard<'_, Child> {
        self.child.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn child_mut(&mut self) -> &mut Child {
        self.child.get_mut().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for ProcessGroupChild {
    fn drop(&mut self) {
        if !self.reaped {
            let _ = self.end();
        }
    }
}
