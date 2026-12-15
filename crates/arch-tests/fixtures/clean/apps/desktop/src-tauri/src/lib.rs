//! The composition root: builds every module and may hold their handlers.
pub mod commands;
pub mod instance_lock;
pub mod open_work_roots;

use std::process::ExitCode;

use sample::wiring::{Handlers, build};

pub fn run() -> ExitCode {
    let handlers: Handlers = build();
    let _roots = open_work_roots::OpenWorkRoots::new(handlers);
    let _lock = instance_lock::InstanceLock::acquire();
    ExitCode::SUCCESS
}
