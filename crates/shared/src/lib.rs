//! Shared kernel of Tack IDE.
//!
//! Everything every module needs and nothing module-specific: typed ids (`Id`, and `SessionId`,
//! the one id of a session every module names), the base error, the
//! cause a module error keeps as its `source` (`FailureCause`), the event bus port (`EventBus`)
//! with its tokio broadcast implementation, the clock port (`Clock`) with a system and a fixed
//! implementation, and the process environment port
//! (`ProcessEnvironment`: what processes started for the user get) with a fixed one and the one
//! rule for its variables' names (`is_same_variable`: no case on Windows), the one
//! command error shape (`command_error!`: the `{ kind, message }` struct the UI receives, a
//! `CommandError`), the one place a failed Tauri command is logged (`report_command_failure`:
//! WARN, DEBUG for the kinds that are expected answers, `CommandFailureKind`), called once at the
//! command boundary (`ReportCommandFailure::report_failure` on the command's result), the one way
//! a command runs its blocking handler (`run_blocking`), the roots the UI may ask about
//! (`KnownRoots`, checked through a `RootAllowList`), the folders the user trusts (`TrustedRoots`:
//! only there may something run the folder's own code by itself), and the path value objects every module
//! validates its inputs with under one normalization rule (`RelativePath`, which never leaves its
//! root, and `AbsolutePath`, the one key of a worktree; `PathError` says why a text is neither),
//! and `PathAlias`, a folder's given and real spellings (a watcher on macOS reports the real one),
//! and how two paths compare as the system compares them (`is_same_path`, `is_within`: no case on
//! Windows).
//!
//! It also holds the one implementation of each concurrency pattern the modules share: an event
//! subscriber whose handlers run on the blocking pool (`EventSubscription::spawn_subscriber`,
//! bursts with `recv_burst`; started on the current runtime, `NoAsyncRuntime` outside one), a
//! job on a thread of its own (`PeriodicJob`), a debounce thread (`Debouncer`), locking that
//! survives a panicked holder (`MutexExt::lock_unpoisoned`), the wait of a process that prints
//! faster than the page reads (`OutputFlow`, one per channel, in `OutputFlows`), the last bytes a
//! process printed (`OutputTail`), and the `Timestamp` conversions (the
//! only epoch-milliseconds to `f64` cast, for the UI).
//!
//! The kernel is **not a layered module**: it has no `domain`/`application`/`infrastructure`/
//! `presentation` folders and is exempt from the sublayer rules of `crates/arch-tests`. Because
//! every module's `domain` depends on it, it is held to the same purity as a domain
//! (`domain-is-pure`): no `sqlx`, `tauri`, `portable_pty` nor OS I/O (`std::fs`, `std::env`,
//! `std::process`, sockets, `tokio::{fs,net,process}`, `notify`, `trash`, `nix`…), and it never
//! depends on a module crate. Of the naming rules, it keeps the two that apply outside sublayers
//! (`sublayer-naming`: no unit-struct namespaces, no `I`-prefixed traits).

mod commands;
mod debounce;
mod environment;
mod errors;
mod events;
mod ids;
mod jobs;
mod output;
mod paths;
mod roots;
mod sync;
mod time;

pub use commands::command_error::CommandError;
pub use commands::command_failure::{
    CommandFailureKind, ReportCommandFailure, report_command_failure,
};
pub use commands::run_blocking::run_blocking;
pub use debounce::debounce_input::DebounceInput;
pub use debounce::debounce_windows::DebounceWindows;
pub use debounce::debouncer::Debouncer;
pub use environment::fixed_process_environment::FixedProcessEnvironment;
pub use environment::process_environment::ProcessEnvironment;
pub use environment::variable_name::{is_same_variable, variable_value};
pub use errors::error_chain::error_chain;
pub use errors::failure_cause::FailureCause;
pub use errors::shared_error::SharedError;
pub use events::broadcast_event_bus::BroadcastEventBus;
pub use events::event_burst::EventBurst;
pub use events::event_bus::EventBus;
pub use events::event_subscription::EventSubscription;
pub use events::subscriber::Subscriber;
pub use ids::id::Id;
pub use ids::session_id::{SessionId, SessionMarker};
pub use jobs::first_tick::FirstTick;
pub use jobs::periodic_job::PeriodicJob;
pub use output::output_flow::OutputFlow;
pub use output::output_flows::OutputFlows;
pub use output::output_tail::OutputTail;
pub use paths::absolute_path::AbsolutePath;
pub use paths::path_alias::PathAlias;
pub use paths::path_comparison::{is_same_path, is_within};
pub use paths::path_error::PathError;
pub use paths::relative_path::RelativePath;
pub use roots::known_roots::KnownRoots;
pub use roots::root_allow_list::RootAllowList;
pub use roots::trusted_roots::TrustedRoots;
pub use sync::mutex_ext::MutexExt;
pub use time::clock::Clock;
pub use time::fixed_clock::FixedClock;
pub use time::system_clock::SystemClock;
pub use time::timestamp::Timestamp;
