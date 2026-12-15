//! Process kernel: no layers (loose files, its own folders, public items in `lib.rs`) and free to
//! start processes and signal process groups. None of the module or purity rules apply.
mod bounded_command;
mod children;

pub use bounded_command::BoundedCommand;

pub const POLL_MILLIS: u64 = 5;

pub struct ProcessGroupChild;
