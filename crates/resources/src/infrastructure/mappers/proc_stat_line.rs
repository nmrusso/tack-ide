use crate::domain::types::process_info::ProcessInfo;

/// `/proc/<pid>/stat` → `ProcessInfo` (proc(5)). The command name sits in parentheses and may
/// hold spaces or parentheses itself, so the fields are counted from the last `)`. Zombies (and
/// dead tasks) are left out: they hold no memory and use no CPU any more.
pub(crate) fn process_info(line: &str, page_size: u64) -> Option<ProcessInfo> {
    let open = line.find('(')?;
    let close = line.rfind(')')?;
    let pid: u32 = line.get(..open)?.trim().parse().ok()?;
    let name = line.get(open + 1..close)?.to_owned();
    // From field 3 on: state, ppid, pgrp, session, tty_nr, tpgid, flags, minflt, cminflt,
    // majflt, cmajflt, utime, stime, cutime, cstime, priority, nice, num_threads,
    // itrealvalue, starttime, vsize, rss…
    let fields: Vec<&str> = line.get(close + 1..)?.split_whitespace().collect();
    if matches!(fields.first(), Some(&("Z" | "X" | "x"))) {
        return None;
    }
    let number = |index: usize| fields.get(index)?.parse::<u64>().ok();
    let utime = number(11)?;
    let stime = number(12)?;
    Some(ProcessInfo {
        pid,
        parent_pid: u32::try_from(number(1)?).ok()?,
        session_id: u32::try_from(number(3)?).ok()?,
        name,
        start_ticks: number(19)?,
        cpu_ticks: utime.saturating_add(stime),
        resident_bytes: number(21)?.saturating_mul(page_size),
    })
}

/// `Pss:` of `/proc/<pid>/smaps_rollup`, in bytes (the file says kB).
pub(crate) fn proportional_set_size(smaps_rollup: &str) -> Option<u64> {
    smaps_rollup.lines().find_map(|line| {
        let kilobytes = line.strip_prefix("Pss:")?.trim().strip_suffix("kB")?;
        kilobytes.trim().parse::<u64>().ok()?.checked_mul(1024)
    })
}

/// The first number of `/proc/uptime` (seconds since boot, two decimals) in milliseconds.
pub(crate) fn uptime_millis(uptime: &str) -> Option<u64> {
    let secs = uptime.split_whitespace().next()?;
    let (whole, fraction) = secs.split_once('.').unwrap_or((secs, "0"));
    let whole: u64 = whole.parse().ok()?;
    let fraction = format!("{fraction:0<3}");
    let millis: u64 = fraction.get(..3)?.parse().ok()?;
    whole.checked_mul(1000)?.checked_add(millis)
}

/// How many `cpuN` lines `/proc/stat` has (the online CPUs).
pub(crate) fn cpu_count(stat: &str) -> u32 {
    let count = stat
        .lines()
        .filter(|line| {
            line.strip_prefix("cpu")
                .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        })
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}
