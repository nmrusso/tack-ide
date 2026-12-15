//! Resources module (TECHNICAL.md §3.5 Resources): how much CPU and memory each session, each
//! terminal no session runs in, and the app itself use — Linux `/proc` only.
//!
//! - Owners: every open session's CLI (the Session module's `ListSessionProcesses`), every
//!   other running terminal (the Terminal module's `ListTerminalProcesses`) and the app (its
//!   own process). Each one's row is its process tree: its root and every descendant (MCP
//!   servers, node workers, the tools it runs), plus what left the tree but stayed in the
//!   process session the root leads; the app's row is its tree (main process, webview, language
//!   servers…) without the others'. A pid is counted once.
//! - Measures (`ProcessStats`, port; `/proc` adapter): CPU as a share of **the whole
//!   machine** (0–100 %: 100 % = all `cpuCount` cores busy, the online CPUs the app's affinity
//!   and cgroup allow), from the CPU time (`utime + stime`)
//!   used between two samples over the time between them (`/proc/uptime`); `null` until there
//!   is an earlier sample. Memory is PSS (`smaps_rollup`, shared pages split among the processes
//!   that map them) or RSS where PSS cannot be read. Each row names its top 3 processes.
//! - Sampling only while watched (`WatchResourceUsage` / `UnwatchResourceUsage`, synchronous
//!   commands): the button's background total (`totals`, no rows, every
//!   `general.resourceTotalRefreshSecs`, 30 s by default, off with 0) and the popover (`full`,
//!   every 2 s while open; it wins over the total and samples at once). A sample that could not
//!   measure CPU is followed within a second. Nobody watching: no sampling and no baseline.
//!   Samples reach the UI as `resource-usage-changed`. `resourceUsage()` is a one-off full
//!   sample that does not move the watchers' baseline.
//!
//! Contract: the event, the ports, the commands/query, the views, the domain model and types
//! the ports name, the Tauri commands and `wiring`.
//! `SampleResourceUsageCommand` (the sampling job's) is exported only with the `test-support`
//! feature.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

#[cfg(any(test, feature = "test-support"))]
pub use application::commands::sample_resource_usage_command::SampleResourceUsageCommand;
pub use application::commands::unwatch_resource_usage_command::UnwatchResourceUsageCommand;
pub use application::commands::watch_resource_usage_command::WatchResourceUsageCommand;
pub use application::mappers::resource_detail_view::ResourceDetailView;
pub use application::mappers::resource_row_kind_view::ResourceRowKindView;
pub use application::mappers::resource_usage_view::ResourceUsageView;
pub use application::ports::resource_owners::ResourceOwners;
pub use application::queries::resource_usage_query::ResourceUsageQuery;
pub use domain::events::resource_usage_sampled::ResourceUsageSampled;
pub use domain::model::process_snapshot::ProcessSnapshot;
pub use domain::services::process_stats::ProcessStats;
pub use domain::types::process_info::ProcessInfo;
pub use domain::types::resource_error::ResourceError;
pub use domain::types::sample_detail::SampleDetail;
pub use domain::types::session_process::SessionProcess;
pub use domain::types::terminal_process::TerminalProcess;
pub use domain::types::usage_owner::UsageOwner;
pub use presentation::commands::resource_usage::resource_usage;
pub use presentation::commands::resources_command_error::{
    ResourcesCommandError, ResourcesErrorKind,
};
pub use presentation::commands::unwatch_resource_usage::unwatch_resource_usage;
pub use presentation::commands::watch_resource_usage::watch_resource_usage;
