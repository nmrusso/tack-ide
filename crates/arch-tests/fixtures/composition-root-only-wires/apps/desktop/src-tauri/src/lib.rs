pub mod cache;
pub mod commands;
pub mod domain;
pub mod instance_lock;
pub mod refresh_roots_handler;
pub mod session_store;

use std::process::ExitCode;

use sample::wiring::Handlers;

pub fn run() -> ExitCode {
    let _handlers = Handlers { count: 0 };
    ExitCode::SUCCESS
}
