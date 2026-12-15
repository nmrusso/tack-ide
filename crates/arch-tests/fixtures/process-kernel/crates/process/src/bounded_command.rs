use std::fs;
use std::process::Command;

use nix::sys::signal::{Signal, killpg};

pub struct BoundedCommand {
    pub command: Command,
}

impl BoundedCommand {
    pub fn alive(group: nix::unistd::Pid) -> bool {
        killpg(group, Signal::SIGCONT).is_ok() && fs::metadata("/proc").is_ok()
    }
}
