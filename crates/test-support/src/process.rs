/// Whether process `pid` is gone: no longer running, or a zombie (or dead) entry nobody reaped
/// yet (its parent is init once its group leader is gone).
#[cfg(target_os = "linux")]
pub fn process_is_gone(pid: u32) -> bool {
    // In `/proc`: `pid (comm) state …`; `comm` may hold spaces and parentheses, the state
    // follows the last `)`.
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return true;
    };
    let state = stat
        .rsplit_once(')')
        .and_then(|(_, rest)| rest.split_whitespace().next());
    matches!(state, Some("Z" | "X") | None)
}

/// Whether process `pid` is gone: no longer running, or a zombie entry nobody reaped yet. There
/// is no `/proc` here: `ps` tells the state (nothing for a process that is not there).
#[cfg(not(target_os = "linux"))]
pub fn process_is_gone(pid: u32) -> bool {
    let output = std::process::Command::new("ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .expect("ps runs");
    let state = String::from_utf8_lossy(&output.stdout);
    let state = state.trim();
    state.is_empty() || state.starts_with('Z')
}

/// Whether process `pid` is in the process table: running, or a zombie nobody reaped yet.
#[cfg(target_os = "linux")]
pub fn process_exists(pid: u32) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
}

/// Whether process `pid` is in the process table: running, or a zombie nobody reaped yet.
#[cfg(not(target_os = "linux"))]
pub fn process_exists(pid: u32) -> bool {
    let output = std::process::Command::new("ps")
        .args(["-o", "pid=", "-p", &pid.to_string()])
        .output()
        .expect("ps runs");
    !String::from_utf8_lossy(&output.stdout).trim().is_empty()
}
