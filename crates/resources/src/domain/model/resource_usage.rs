use std::cmp::Ordering;
use std::collections::HashMap;

use shared::Timestamp;

use crate::domain::model::process_snapshot::ProcessSnapshot;
use crate::domain::types::process_group::ProcessGroup;
use crate::domain::types::process_usage::ProcessUsage;
use crate::domain::types::sample_detail::SampleDetail;
use crate::domain::types::usage_row::UsageRow;
use crate::domain::types::usage_totals::UsageTotals;

/// What the app's processes use at one sample: per owner (`Full`) and in total. CPU is a share
/// of the whole machine (`100.0` = all `cpu_count` cores busy; never over 100), `None` until
/// there is an earlier sample to compare with; memory is PSS (each
/// shared page split among the processes that map it, so shared libraries are not counted
/// over and over; macOS: the physical footprint) or RSS for a process whose PSS cannot be read.
#[derive(Debug, Clone, PartialEq)]
pub struct ResourceUsage {
    pub detail: SampleDetail,
    pub sampled_at: Timestamp,
    pub cpu_count: u32,
    /// One per owner, in the groups' order (`Totals`: none).
    pub rows: Vec<UsageRow>,
    pub totals: UsageTotals,
}

/// What `ResourceUsage::measure` reads.
pub struct Measurement<'a> {
    pub groups: &'a [ProcessGroup],
    pub current: &'a ProcessSnapshot,
    pub earlier: Option<&'a ProcessSnapshot>,
    /// PSS (macOS: physical footprint) by pid, for the processes where it could be read.
    pub proportional_memory: &'a HashMap<u32, u64>,
    pub detail: SampleDetail,
    pub sampled_at: Timestamp,
}

impl ResourceUsage {
    /// How many of a row's processes it names.
    pub const TOP: usize = 3;

    /// Adds up each group's processes (busiest first in `top`) and every group into the totals.
    pub fn measure(measurement: &Measurement<'_>) -> Self {
        let rows: Vec<UsageRow> = measurement
            .groups
            .iter()
            .map(|group| row(measurement, group))
            .collect();
        let totals = UsageTotals {
            cpu_percent: measurement
                .earlier
                .map(|_| machine_share(rows.iter().filter_map(|row| row.cpu_percent))),
            memory_bytes: rows.iter().map(|row| row.memory_bytes).sum(),
            process_count: rows.iter().map(|row| row.process_count).sum(),
        };
        Self {
            detail: measurement.detail,
            sampled_at: measurement.sampled_at,
            cpu_count: measurement.current.cpu_count(),
            rows: if measurement.detail == SampleDetail::Full {
                rows
            } else {
                Vec::new()
            },
            totals,
        }
    }

    /// Whether its CPU figures could be measured (there was an earlier sample).
    pub fn measured_cpu(&self) -> bool {
        self.totals.cpu_percent.is_some()
    }
}

fn row(measurement: &Measurement<'_>, group: &ProcessGroup) -> UsageRow {
    let mut processes: Vec<ProcessUsage> = group
        .pids
        .iter()
        .filter_map(|pid| process_usage(measurement, *pid))
        .collect();
    let cpu_percent = measurement
        .earlier
        .map(|_| machine_share(processes.iter().filter_map(|process| process.cpu_percent)));
    let memory_bytes = processes.iter().map(|process| process.memory_bytes).sum();
    let process_count = u32::try_from(processes.len()).unwrap_or(u32::MAX);
    let top = if measurement.detail == SampleDetail::Full {
        processes.sort_by(busiest_first);
        processes.truncate(ResourceUsage::TOP);
        processes
    } else {
        Vec::new()
    };
    UsageRow {
        owner: group.owner.clone(),
        cpu_percent,
        memory_bytes,
        process_count,
        top,
    }
}

fn process_usage(measurement: &Measurement<'_>, pid: u32) -> Option<ProcessUsage> {
    let process = measurement.current.process(pid)?;
    Some(ProcessUsage {
        pid,
        name: process.name.clone(),
        cpu_percent: measurement
            .earlier
            .and_then(|earlier| measurement.current.cpu_percent_since(earlier, pid)),
        memory_bytes: measurement
            .proportional_memory
            .get(&pid)
            .copied()
            .unwrap_or(process.resident_bytes),
    })
}

/// Shares of the machine added up: never over the whole machine (rounding between two samples
/// can make busy processes add up to a little more).
fn machine_share(shares: impl Iterator<Item = f64>) -> f64 {
    shares.sum::<f64>().min(100.0)
}

/// More CPU first, then more memory, then the lower pid.
fn busiest_first(a: &ProcessUsage, b: &ProcessUsage) -> Ordering {
    let cpu = |process: &ProcessUsage| process.cpu_percent.unwrap_or(0.0);
    cpu(b)
        .total_cmp(&cpu(a))
        .then(b.memory_bytes.cmp(&a.memory_bytes))
        .then(a.pid.cmp(&b.pid))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::domain::types::process_info::ProcessInfo;
    use crate::domain::types::usage_owner::UsageOwner;

    fn process(pid: u32, name: &str, cpu_ticks: u64, resident_bytes: u64) -> ProcessInfo {
        ProcessInfo {
            pid,
            parent_pid: 1,
            session_id: 1,
            name: name.to_owned(),
            start_ticks: 100,
            cpu_ticks,
            resident_bytes,
        }
    }

    fn snapshot(secs: u64, processes: Vec<ProcessInfo>) -> ProcessSnapshot {
        ProcessSnapshot::new(Duration::from_secs(secs), 100, 4, processes)
    }

    fn session(pids: &[u32]) -> ProcessGroup {
        ProcessGroup {
            owner: UsageOwner::Session {
                session_id: "s".to_owned(),
                name: "api".to_owned(),
                provider: "claude".to_owned(),
                project_name: Some("acme".to_owned()),
            },
            pids: pids.to_vec(),
        }
    }

    fn app(pids: &[u32]) -> ProcessGroup {
        ProcessGroup {
            owner: UsageOwner::App,
            pids: pids.to_vec(),
        }
    }

    fn earlier() -> ProcessSnapshot {
        snapshot(
            100,
            vec![
                process(10, "app", 1_000, 0),
                process(20, "claude", 1_000, 0),
                process(21, "node", 0, 0),
                process(22, "node", 0, 0),
                process(23, "git", 0, 0),
            ],
        )
    }

    /// 2 s after `earlier` on 4 cores: claude used 1 s of CPU (12.5 % of the machine), one
    /// node 0.2 s (2.5 %), the other none; git ended; the app used 0.1 s (1.25 %).
    fn current() -> ProcessSnapshot {
        snapshot(
            102,
            vec![
                process(10, "app", 1_010, 300_000_000),
                process(20, "claude", 1_100, 400_000_000),
                process(21, "node", 20, 90_000_000),
                process(22, "node", 0, 50_000_000),
            ],
        )
    }

    fn measure(
        groups: &[ProcessGroup],
        earlier: Option<&ProcessSnapshot>,
        pss: &HashMap<u32, u64>,
        detail: SampleDetail,
    ) -> ResourceUsage {
        ResourceUsage::measure(&Measurement {
            groups,
            current: &current(),
            earlier,
            proportional_memory: pss,
            detail,
            sampled_at: Timestamp::from_millis(5_000),
        })
    }

    fn close(actual: Option<f64>, expected: f64) -> bool {
        actual.is_some_and(|actual| (actual - expected).abs() < 1e-9)
    }

    #[test]
    fn a_row_adds_up_its_processes_and_names_the_busiest() {
        let pss = HashMap::from([(20, 250_000_000), (21, 60_000_000)]);
        let groups = [session(&[20, 21, 22, 23]), app(&[10])];

        let usage = measure(&groups, Some(&earlier()), &pss, SampleDetail::Full);

        let row = &usage.rows[0];
        assert!(close(row.cpu_percent, 15.0));
        // PSS where readable, RSS for the rest; the process that ended is not counted.
        assert_eq!(row.memory_bytes, 250_000_000 + 60_000_000 + 50_000_000);
        assert_eq!(row.process_count, 3);
        let top: Vec<(u32, &str)> = row
            .top
            .iter()
            .map(|process| (process.pid, process.name.as_str()))
            .collect();
        assert_eq!(top, vec![(20, "claude"), (21, "node"), (22, "node")]);
        assert!(close(row.top[0].cpu_percent, 12.5));
        assert_eq!(row.top[0].memory_bytes, 250_000_000);
    }

    #[test]
    fn the_top_list_is_capped_and_breaks_cpu_ties_by_memory() {
        let groups = [app(&[10, 20, 21, 22])];
        let quiet = snapshot(100, current().process(10).into_iter().cloned().collect());

        let usage = ResourceUsage::measure(&Measurement {
            groups: &groups,
            current: &current(),
            earlier: Some(&quiet),
            proportional_memory: &HashMap::new(),
            detail: SampleDetail::Full,
            sampled_at: Timestamp::from_millis(0),
        });

        // Only the app's own process was measured before: the others count nothing.
        let top: Vec<u32> = usage.rows[0].top.iter().map(|p| p.pid).collect();
        assert_eq!(top, vec![20, 10, 21]);
        assert_eq!(usage.rows[0].top.len(), ResourceUsage::TOP);
    }

    #[test]
    fn totals_add_every_row() {
        let groups = [session(&[20, 21, 22]), app(&[10])];

        let usage = measure(
            &groups,
            Some(&earlier()),
            &HashMap::new(),
            SampleDetail::Full,
        );

        assert!(close(usage.totals.cpu_percent, 16.25));
        assert_eq!(usage.totals.memory_bytes, 840_000_000);
        assert_eq!(usage.totals.process_count, 4);
        assert_eq!(usage.cpu_count, 4);
        assert_eq!(usage.sampled_at, Timestamp::from_millis(5_000));
        assert!(usage.measured_cpu());
    }

    #[test]
    fn without_an_earlier_sample_there_is_memory_but_no_cpu() {
        let groups = [session(&[20, 21]), app(&[10])];

        let usage = measure(&groups, None, &HashMap::new(), SampleDetail::Full);

        assert_eq!(usage.rows[0].cpu_percent, None);
        assert_eq!(usage.rows[0].top[0].cpu_percent, None);
        assert_eq!(usage.totals.cpu_percent, None);
        assert_eq!(usage.totals.memory_bytes, 790_000_000);
        assert!(!usage.measured_cpu());
    }

    #[test]
    fn a_totals_sample_has_no_rows_but_the_same_totals() {
        let groups = [session(&[20, 21, 22]), app(&[10])];
        let full = measure(
            &groups,
            Some(&earlier()),
            &HashMap::new(),
            SampleDetail::Full,
        );

        let totals = measure(
            &groups,
            Some(&earlier()),
            &HashMap::new(),
            SampleDetail::Totals,
        );

        assert!(totals.rows.is_empty());
        assert_eq!(totals.totals, full.totals);
        assert_eq!(totals.detail, SampleDetail::Totals);
    }

    #[test]
    fn a_row_and_the_totals_never_exceed_the_whole_machine() {
        // Rounding between two samples can make busy processes add up to more than 100 %.
        let idle = snapshot(100, vec![process(20, "a", 0, 0), process(21, "b", 0, 0)]);
        let busy = snapshot(
            102,
            vec![process(20, "a", 500, 0), process(21, "b", 500, 0)],
        );
        let groups = [session(&[20, 21])];

        let usage = ResourceUsage::measure(&Measurement {
            groups: &groups,
            current: &busy,
            earlier: Some(&idle),
            proportional_memory: &HashMap::new(),
            detail: SampleDetail::Full,
            sampled_at: Timestamp::from_millis(0),
        });

        assert_eq!(usage.rows[0].cpu_percent, Some(100.0));
        assert_eq!(usage.totals.cpu_percent, Some(100.0));
    }

    #[test]
    fn an_owner_with_nothing_running_is_an_empty_row() {
        let groups = [session(&[]), app(&[10])];

        let usage = measure(
            &groups,
            Some(&earlier()),
            &HashMap::new(),
            SampleDetail::Full,
        );

        assert_eq!(usage.rows[0].process_count, 0);
        assert_eq!(usage.rows[0].memory_bytes, 0);
        assert!(close(usage.rows[0].cpu_percent, 0.0));
        assert!(usage.rows[0].top.is_empty());
    }
}
