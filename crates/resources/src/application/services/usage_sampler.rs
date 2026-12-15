use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use shared::{Clock, MutexExt};

use crate::application::ports::resource_owners::ResourceOwners;
use crate::domain::model::process_snapshot::ProcessSnapshot;
use crate::domain::model::resource_usage::{Measurement, ResourceUsage};
use crate::domain::services::process_stats::ProcessStats;
use crate::domain::types::owner_root::OwnerRoot;
use crate::domain::types::resource_error::ResourceError;
use crate::domain::types::sample_detail::SampleDetail;
use crate::domain::types::session_process::SessionProcess;
use crate::domain::types::terminal_process::TerminalProcess;
use crate::domain::types::usage_owner::UsageOwner;

/// Takes samples: who owns what now (sessions, then the terminals no session's CLI runs in),
/// the system's processes, their PSS, and the CPU time compared with the previous sample (the
/// baseline, kept for the measured processes only).
pub(crate) struct UsageSampler {
    stats: Arc<dyn ProcessStats>,
    owners: Arc<dyn ResourceOwners>,
    clock: Arc<dyn Clock>,
    baseline: Mutex<Option<ProcessSnapshot>>,
}

impl UsageSampler {
    pub(crate) fn new(
        stats: Arc<dyn ProcessStats>,
        owners: Arc<dyn ResourceOwners>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            stats,
            owners,
            clock,
            baseline: Mutex::new(None),
        }
    }

    /// A sample at `detail`; it becomes the next one's baseline.
    pub(crate) fn sample(&self, detail: SampleDetail) -> Result<ResourceUsage, ResourceError> {
        self.measure(detail, true)
    }

    /// A sample at `detail` that leaves the baseline as it is (a one-off read).
    pub(crate) fn peek(&self, detail: SampleDetail) -> Result<ResourceUsage, ResourceError> {
        self.measure(detail, false)
    }

    /// The next sample has nothing to compare CPU with (nobody watched for a while: an average
    /// over that gap would mislead).
    pub(crate) fn forget_baseline(&self) {
        *self.baseline() = None;
    }

    fn measure(&self, detail: SampleDetail, keep: bool) -> Result<ResourceUsage, ResourceError> {
        let owners = owner_roots(self.owners.sessions(), self.owners.terminals());
        let current = self.stats.snapshot()?;
        let groups = current.groups(&owners, self.stats.own_pid());
        let measured: HashSet<u32> = groups
            .iter()
            .flat_map(|group| group.pids.iter().copied())
            .collect();
        let proportional_memory: HashMap<u32, u64> = measured
            .iter()
            .filter_map(|pid| {
                self.stats
                    .proportional_memory(*pid)
                    .map(|bytes| (*pid, bytes))
            })
            .collect();
        let mut baseline = self.baseline();
        let usage = ResourceUsage::measure(&Measurement {
            groups: &groups,
            current: &current,
            earlier: baseline.as_ref(),
            proportional_memory: &proportional_memory,
            detail,
            sampled_at: self.clock.now(),
        });
        if keep {
            *baseline = Some(current.retaining(&measured));
        }
        Ok(usage)
    }

    fn baseline(&self) -> MutexGuard<'_, Option<ProcessSnapshot>> {
        self.baseline.lock_unpoisoned()
    }
}

/// The rows to measure: every open session (tab order), then each running terminal that is not
/// a session's CLI (by terminal id), named after its session when that one is open.
fn owner_roots(sessions: Vec<SessionProcess>, terminals: Vec<TerminalProcess>) -> Vec<OwnerRoot> {
    let session_pids: HashSet<u32> = sessions.iter().filter_map(|session| session.pid).collect();
    let names: HashMap<String, String> = sessions
        .iter()
        .map(|session| (session.session_id.clone(), session.name.clone()))
        .collect();
    let mut others: Vec<TerminalProcess> = terminals
        .into_iter()
        .filter(|terminal| !session_pids.contains(&terminal.pid))
        .collect();
    others.sort_by(|a, b| a.terminal_id.cmp(&b.terminal_id));
    let mut roots: Vec<OwnerRoot> = sessions
        .into_iter()
        .map(|session| OwnerRoot {
            pid: session.pid,
            owner: UsageOwner::Session {
                session_id: session.session_id,
                name: session.name,
                provider: session.provider,
                project_name: session.project_name,
            },
        })
        .collect();
    roots.extend(others.into_iter().map(|terminal| OwnerRoot {
        pid: Some(terminal.pid),
        owner: UsageOwner::Terminal {
            session_name: names.get(&terminal.session_id).cloned(),
            terminal_id: terminal.terminal_id,
            session_id: terminal.session_id,
        },
    }));
    roots
}
