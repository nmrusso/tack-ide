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

/// Whether process `pid` is gone: no longer running, exiting (`E`: it runs no more of its code,
/// and may have left its session already), or a zombie entry nobody reaped yet. There is no
/// `/proc` here: `ps` tells the state (nothing for a process that is not there).
#[cfg(all(unix, not(target_os = "linux")))]
pub fn process_is_gone(pid: u32) -> bool {
    let output = std::process::Command::new("ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .expect("ps runs");
    let state = String::from_utf8_lossy(&output.stdout);
    let state = state.trim();
    // The run state first (`Z`: a zombie), then flags (`E`: exiting).
    state.is_empty() || state.starts_with('Z') || state.contains('E')
}

/// Whether process `pid` is in the process table: running, or a zombie nobody reaped yet.
#[cfg(target_os = "linux")]
pub fn process_exists(pid: u32) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
}

/// Whether process `pid` is in the process table: running, or a zombie nobody reaped yet.
#[cfg(all(unix, not(target_os = "linux")))]
pub fn process_exists(pid: u32) -> bool {
    let output = std::process::Command::new("ps")
        .args(["-o", "pid=", "-p", &pid.to_string()])
        .output()
        .expect("ps runs");
    !String::from_utf8_lossy(&output.stdout).trim().is_empty()
}

/// Whether process `pid` is gone (Windows has no zombies): `tasklist` does not list it.
#[cfg(windows)]
pub fn process_is_gone(pid: u32) -> bool {
    !process_exists(pid)
}

/// Whether process `pid` runs: `tasklist` lists it (one CSV line, its pid quoted).
#[cfg(windows)]
pub fn process_exists(pid: u32) -> bool {
    let output = std::process::Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
        .output()
        .expect("tasklist runs");
    String::from_utf8_lossy(&output.stdout).contains(&format!("\"{pid}\""))
}

/// Ends process `pid` at once (`SIGKILL`; `taskkill /F` on Windows), whatever it is doing. For a
/// process the test started itself, known by its pid only.
pub fn kill_process(pid: u32) {
    #[cfg(unix)]
    let ended = std::process::Command::new("kill")
        .args(["-KILL", &pid.to_string()])
        .output();
    #[cfg(not(unix))]
    let ended = std::process::Command::new("taskkill")
        .args(["/F", "/PID", &pid.to_string()])
        .output();
    ended.expect("the kill command runs");
}
