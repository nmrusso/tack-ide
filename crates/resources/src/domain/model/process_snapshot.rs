use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Duration;

use crate::domain::types::owner_root::OwnerRoot;
use crate::domain::types::process_group::ProcessGroup;
use crate::domain::types::process_info::ProcessInfo;
use crate::domain::types::usage_owner::UsageOwner;

/// Every process of the system at one moment, with what it takes to compare two moments: the
/// time when it was taken (since boot on Linux, since 1970 on macOS and Windows; start times count from the
/// same moment), the clock tick rate CPU times are counted in and how many
/// CPUs the app's processes can use (the online ones its affinity and cgroup allow).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessSnapshot {
    uptime: Duration,
    ticks_per_second: u64,
    cpu_count: u32,
    processes: HashMap<u32, ProcessInfo>,
}

impl ProcessSnapshot {
    pub fn new(
        uptime: Duration,
        ticks_per_second: u64,
        cpu_count: u32,
        processes: impl IntoIterator<Item = ProcessInfo>,
    ) -> Self {
        Self {
            uptime,
            ticks_per_second: ticks_per_second.max(1),
            cpu_count: cpu_count.max(1),
            processes: processes
                .into_iter()
                .map(|process| (process.pid, process))
                .collect(),
        }
    }

    /// When it was taken (since boot on Linux, since 1970 on macOS and Windows).
    pub fn uptime(&self) -> Duration {
        self.uptime
    }

    pub fn ticks_per_second(&self) -> u64 {
        self.ticks_per_second
    }

    pub fn cpu_count(&self) -> u32 {
        self.cpu_count
    }

    pub fn process(&self, pid: u32) -> Option<&ProcessInfo> {
        self.processes.get(&pid)
    }

    pub fn len(&self) -> usize {
        self.processes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.processes.is_empty()
    }

    /// The same moment with only `pids` (what the next sample compares with).
    pub(crate) fn retaining(mut self, pids: &HashSet<u32>) -> Self {
        self.processes.retain(|pid, _| pids.contains(pid));
        self
    }

    /// The share of the whole machine `pid` used since `earlier`: its CPU time over the time
    /// between the two times the CPU count (`100.0` = every core busy the whole time; one busy
    /// core of 8 is `12.5`), never over 100. A process `earlier` did not have (or had under the
    /// same pid, but a different one) started since: all its CPU time counts. `None` when `pid`
    /// is not here or no time passed between the two.
    pub fn cpu_percent_since(&self, earlier: &Self, pid: u32) -> Option<f64> {
        let now = self.process(pid)?;
        let elapsed = self.uptime.checked_sub(earlier.uptime)?.as_secs_f64();
        if elapsed <= 0.0 {
            return None;
        }
        let used = match earlier.process(pid) {
            Some(before) if before.start_ticks == now.start_ticks => {
                now.cpu_ticks.saturating_sub(before.cpu_ticks)
            }
            _ if self.started_after(now, earlier) => now.cpu_ticks,
            // It ran then but was not measured: nothing to compare with.
            _ => 0,
        };
        let capacity = elapsed * f64::from(self.cpu_count);
        Some((ticks_as_secs(used, self.ticks_per_second) / capacity * 100.0).min(100.0))
    }

    /// Splits the processes among `owners` and the app (`app_pid`'s tree): each owner gets its
    /// root's tree — its descendants, and the members of the process session it leads that left
    /// the tree (a daemonized helper) — without the other owners' trees; the app gets what is
    /// left of its own. Owners keep their order, the app comes last; a pid is never in two
    /// groups. An owner whose root is not running gets no process.
    pub fn groups(&self, owners: &[OwnerRoot], app_pid: u32) -> Vec<ProcessGroup> {
        let tree = ProcessTree::of(self);
        let roots: HashSet<u32> = owners.iter().filter_map(|owner| owner.pid).collect();
        let mut groups: Vec<(ProcessGroup, Option<u32>)> = owners
            .iter()
            .map(|owner| {
                let group = ProcessGroup {
                    owner: owner.owner.clone(),
                    pids: Vec::new(),
                };
                (group, owner.pid.filter(|pid| self.process(*pid).is_some()))
            })
            .collect();
        groups.push((
            ProcessGroup {
                owner: UsageOwner::App,
                pids: Vec::new(),
            },
            Some(app_pid).filter(|pid| self.process(*pid).is_some()),
        ));
        let mut taken: HashSet<u32> = HashSet::new();
        // First every tree, then what left a tree but stayed in its root's process session:
        // a process under another root is that root's even when it is in this one's session.
        for (group, root) in &mut groups {
            if let Some(root) = *root {
                group.pids = tree.descendants(root, vec![root], &roots, &mut taken);
            }
        }
        for (group, root) in &mut groups {
            if let Some(root) = root.filter(|root| self.leads_its_session(*root)) {
                let detached = tree.session_members(root);
                let mut more = tree.descendants(root, detached, &roots, &mut taken);
                group.pids.append(&mut more);
            }
        }
        groups.into_iter().map(|(group, _)| group).collect()
    }

    fn leads_its_session(&self, pid: u32) -> bool {
        self.process(pid)
            .is_some_and(|process| process.session_id == pid)
    }

    fn started_after(&self, process: &ProcessInfo, earlier: &Self) -> bool {
        ticks_as_secs(process.start_ticks, self.ticks_per_second) >= earlier.uptime.as_secs_f64()
    }
}

fn ticks_as_secs(ticks: u64, ticks_per_second: u64) -> f64 {
    // Exact enough: ticks stay far below 2^52.
    ticks as f64 / ticks_per_second as f64
}

/// Who started whom in a snapshot, and the members of each process session.
struct ProcessTree {
    children: HashMap<u32, Vec<u32>>,
    sessions: HashMap<u32, Vec<u32>>,
}

impl ProcessTree {
    fn of(snapshot: &ProcessSnapshot) -> Self {
        let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
        let mut sessions: HashMap<u32, Vec<u32>> = HashMap::new();
        for process in snapshot.processes.values() {
            children
                .entry(process.parent_pid)
                .or_default()
                .push(process.pid);
            sessions
                .entry(process.session_id)
                .or_default()
                .push(process.pid);
        }
        for pids in children.values_mut().chain(sessions.values_mut()) {
            pids.sort_unstable();
        }
        Self { children, sessions }
    }

    /// The members of the process session `leader` leads.
    fn session_members(&self, leader: u32) -> Vec<u32> {
        self.sessions.get(&leader).cloned().unwrap_or_default()
    }

    /// `start` and every descendant, except what is `taken` already (which then takes them)
    /// and the trees of the `roots` other than `root`.
    fn descendants(
        &self,
        root: u32,
        start: Vec<u32>,
        roots: &HashSet<u32>,
        taken: &mut HashSet<u32>,
    ) -> Vec<u32> {
        let mut queue: VecDeque<u32> = start.into();
        let mut members = Vec::new();
        while let Some(pid) = queue.pop_front() {
            if (pid != root && roots.contains(&pid)) || !taken.insert(pid) {
                continue;
            }
            members.push(pid);
            queue.extend(self.children.get(&pid).into_iter().flatten().copied());
        }
        members
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A process started `start_secs` after boot that used `cpu_secs` of CPU so far (100
    /// ticks a second), in its parent's session unless it leads its own.
    pub(crate) fn process(pid: u32, parent: u32, session: u32, name: &str) -> ProcessInfo {
        ProcessInfo {
            pid,
            parent_pid: parent,
            session_id: session,
            name: name.to_owned(),
            start_ticks: 100,
            cpu_ticks: 0,
            resident_bytes: 1_000,
        }
    }

    pub(crate) fn at(secs: u64, processes: Vec<ProcessInfo>) -> ProcessSnapshot {
        ProcessSnapshot::new(Duration::from_secs(secs), 100, 8, processes)
    }

    fn with_cpu(mut process: ProcessInfo, ticks: u64) -> ProcessInfo {
        process.cpu_ticks = ticks;
        process
    }

    fn started(mut process: ProcessInfo, start_ticks: u64) -> ProcessInfo {
        process.start_ticks = start_ticks;
        process
    }

    fn session(id: &str, pid: u32) -> OwnerRoot {
        OwnerRoot {
            owner: UsageOwner::Session {
                session_id: id.to_owned(),
                name: id.to_owned(),
                provider: "claude".to_owned(),
                project_name: None,
            },
            pid: Some(pid),
        }
    }

    /// The app (10) with its webview (11) and a language server (12); session A's CLI (20,
    /// its own process session) with an MCP server (21) and its node worker (22); session B's
    /// (30); a daemon session A's CLI started that went to init (23, still in A's process
    /// session); and an unrelated process (99).
    fn system() -> ProcessSnapshot {
        at(
            100,
            vec![
                process(1, 0, 1, "systemd"),
                process(10, 1, 10, "tack-ide"),
                process(11, 10, 10, "WebKitWebProces"),
                process(12, 10, 10, "rust-analyzer"),
                process(20, 10, 20, "claude"),
                process(21, 20, 20, "node"),
                process(22, 21, 20, "node"),
                process(23, 1, 20, "daemon"),
                process(30, 10, 30, "codex"),
                process(99, 1, 99, "firefox"),
            ],
        )
    }

    fn pids(groups: &[ProcessGroup]) -> Vec<Vec<u32>> {
        groups
            .iter()
            .map(|group| {
                let mut pids = group.pids.clone();
                pids.sort_unstable();
                pids
            })
            .collect()
    }

    #[test]
    fn each_session_gets_its_tree_and_the_app_what_is_left_of_its_own() {
        let groups = system().groups(&[session("a", 20), session("b", 30)], 10);

        assert_eq!(
            pids(&groups),
            vec![vec![20, 21, 22, 23], vec![30], vec![10, 11, 12]]
        );
        assert_eq!(groups[2].owner, UsageOwner::App);
    }

    #[test]
    fn a_session_whose_cli_does_not_run_gets_no_process() {
        let not_running = OwnerRoot {
            pid: None,
            ..session("a", 0)
        };
        let gone = session("b", 77);

        let groups = system().groups(&[not_running, gone], 10);

        assert_eq!(pids(&groups)[..2], [Vec::<u32>::new(), Vec::new()]);
        assert_eq!(pids(&groups)[2], vec![10, 11, 12, 20, 21, 22, 30]);
    }

    #[test]
    fn a_pid_is_never_counted_twice() {
        // A terminal whose shell runs inside session A's tree.
        let nested = OwnerRoot {
            owner: UsageOwner::Terminal {
                terminal_id: "t".to_owned(),
                session_id: "a".to_owned(),
                session_name: None,
            },
            pid: Some(21),
        };

        let groups = system().groups(&[session("a", 20), nested], 10);

        assert_eq!(pids(&groups)[..2], [vec![20, 23], vec![21, 22]]);
    }

    #[test]
    fn cpu_is_the_share_of_the_whole_machine_since_the_earlier_sample() {
        let earlier = at(100, vec![with_cpu(process(20, 1, 20, "claude"), 1_000)]);
        // 2 s later it used 3 s of CPU: one and a half of the 8 cores.
        let now = at(102, vec![with_cpu(process(20, 1, 20, "claude"), 1_300)]);

        assert_eq!(now.cpu_percent_since(&earlier, 20), Some(18.75));
    }

    #[test]
    fn cpu_never_exceeds_the_whole_machine() {
        let earlier = at(100, vec![with_cpu(process(20, 1, 20, "claude"), 0)]);
        // 20 s of CPU in 2 s on 8 cores: more than the machine has (a skewed clock).
        let now = at(102, vec![with_cpu(process(20, 1, 20, "claude"), 2_000)]);

        assert_eq!(now.cpu_percent_since(&earlier, 20), Some(100.0));
    }

    #[test]
    fn a_process_started_since_counts_all_its_cpu_time() {
        let earlier = at(100, vec![]);
        let now = at(
            102,
            vec![started(with_cpu(process(21, 1, 1, "node"), 400), 10_100)],
        );

        // 4 s of CPU in 2 s: two of the 8 cores.
        assert_eq!(now.cpu_percent_since(&earlier, 21), Some(25.0));
    }

    #[test]
    fn a_reused_pid_is_a_new_process() {
        let earlier = at(100, vec![with_cpu(process(21, 1, 1, "old"), 5_000)]);
        let now = at(
            104,
            vec![started(with_cpu(process(21, 1, 1, "new"), 800), 10_200)],
        );

        assert_eq!(now.cpu_percent_since(&earlier, 21), Some(25.0));
    }

    #[test]
    fn a_process_that_ran_then_but_was_not_measured_counts_nothing() {
        let earlier = at(100, vec![]);
        let now = at(102, vec![with_cpu(process(21, 1, 1, "node"), 900)]);

        assert_eq!(now.cpu_percent_since(&earlier, 21), Some(0.0));
    }

    #[test]
    fn no_cpu_without_time_between_or_for_a_process_that_died() {
        let earlier = at(100, vec![with_cpu(process(21, 1, 1, "node"), 10)]);
        let same_time = at(100, vec![with_cpu(process(21, 1, 1, "node"), 20)]);
        let after_it_died = at(102, vec![]);

        assert_eq!(same_time.cpu_percent_since(&earlier, 21), None);
        assert_eq!(after_it_died.cpu_percent_since(&earlier, 21), None);
    }

    #[test]
    fn a_counter_that_went_back_counts_nothing() {
        let earlier = at(100, vec![with_cpu(process(21, 1, 1, "node"), 500)]);
        let now = at(102, vec![with_cpu(process(21, 1, 1, "node"), 400)]);

        assert_eq!(now.cpu_percent_since(&earlier, 21), Some(0.0));
    }

    #[test]
    fn retaining_keeps_only_the_given_pids() {
        let kept = system().retaining(&HashSet::from([20, 21]));

        assert_eq!(kept.len(), 2);
        assert!(kept.process(20).is_some() && kept.process(99).is_none());
    }
}
