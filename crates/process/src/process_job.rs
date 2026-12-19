//! Windows job objects: what a child the app starts, and everything it starts in turn, end with.

use std::io;
use std::os::windows::io::{AsRawHandle, RawHandle};
use std::process::Child;
use std::sync::{Mutex, MutexGuard, PoisonError};

use win32job::{ExtendedLimitInfo, Job};

/// A job object holding a child and every process it starts (Windows has no process groups nor
/// sessions; a job is what keeps them together).
///
/// - Its processes are ended when it is [terminated](Self::terminate), dropped, or when the app
///   itself ends in any way (the job kills its processes when its last handle closes, and only
///   the app holds one).
/// - [`release`](Self::release) lets them go on instead, as a process group is left alone on
///   Unix once its leader is reaped.
/// - A process is put in it right after it started: what it starts before that instant (a
///   program still loading, so in practice nothing) is not in it. The standard library starts
///   no process suspended without `unsafe`.
#[derive(Debug)]
pub struct ProcessJob {
    /// `None` once terminated or released.
    job: Mutex<Option<Job>>,
}

impl ProcessJob {
    /// An empty job that ends its processes when its last handle closes.
    ///
    /// # Errors
    ///
    /// The system's, when the job cannot be made.
    pub fn new() -> io::Result<Self> {
        let mut limits = ExtendedLimitInfo::new();
        limits.limit_kill_on_job_close();
        let job = Job::create_with_limit_info(&limits)?;
        Ok(Self {
            job: Mutex::new(Some(job)),
        })
    }

    /// A job holding `child` (started by the standard library).
    ///
    /// # Errors
    ///
    /// The system's, when the job cannot be made or the child put in it.
    pub fn of_child(child: &Child) -> io::Result<Self> {
        let job = Self::new()?;
        job.assign(child.as_raw_handle())?;
        Ok(job)
    }

    /// Puts the process whose handle is `process` in the job (and what it starts from now on).
    ///
    /// # Errors
    ///
    /// The system's (the process is gone, or a job it is in forbids it); `NotConnected` once the
    /// job was terminated or released.
    pub fn assign(&self, process: RawHandle) -> io::Result<()> {
        let job = self.lock();
        let job = job
            .as_ref()
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotConnected))?;
        job.assign_process(process as isize)?;
        Ok(())
    }

    /// The pids of the processes in the job that still run. Empty once it was terminated or
    /// released, or when it cannot be read.
    pub fn members(&self) -> Vec<u32> {
        let job = self.lock();
        let Some(job) = job.as_ref() else {
            return Vec::new();
        };
        match job.query_process_id_list() {
            Ok(pids) => pids
                .into_iter()
                .filter_map(|pid| u32::try_from(pid).ok())
                .collect(),
            Err(error) => {
                tracing::warn!(%error, "cannot list the processes of a job");
                Vec::new()
            }
        }
    }

    /// Ends every process in the job, at once. Nothing once terminated or released.
    pub fn terminate(&self) {
        // Closing its only handle ends its processes (`limit_kill_on_job_close`).
        drop(self.lock().take());
    }

    /// Lets the processes in the job go on without it. Nothing once terminated or released.
    pub fn release(&self) {
        let Some(job) = self.lock().take() else {
            return;
        };
        if let Err(error) = job.set_extended_limit_info(&ExtendedLimitInfo::new()) {
            // Closing it now would end them: keep it (and them) until the app ends.
            tracing::warn!(%error, "cannot release the processes of a job");
            *self.lock() = Some(job);
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<Job>> {
        self.job.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
