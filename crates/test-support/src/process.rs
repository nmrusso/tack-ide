use std::fs;

/// Whether process `pid` is gone: no longer in `/proc`, or a zombie (or dead) entry nobody
/// reaped yet (its parent is init once its group leader is gone). Linux only.
pub fn process_is_gone(pid: u32) -> bool {
    let Ok(stat) = fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return true;
    };
    // `pid (comm) state …`: `comm` may hold spaces and parentheses, the state follows the last `)`.
    let state = stat
        .rsplit_once(')')
        .and_then(|(_, rest)| rest.split_whitespace().next());
    matches!(state, Some("Z" | "X") | None)
}
