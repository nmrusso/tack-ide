// Offender: a Tauri command starting a process itself (renamed import).
use process::ProcessGroupChild as Child;

pub fn run_check(command: &mut std::process::Command) -> bool {
    Child::spawn(command).is_ok()
}
