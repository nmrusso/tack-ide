//! Builds the Resources module: the system's process table as the `ProcessStats` (`/proc` on
//! Linux, `libproc` on macOS, `sysinfo` on Windows), the Session and Terminal modules
//! as the `ResourceOwners`, the sampler, the watch and every handler. The composition root
//! manages `ResourceHandlers` as Tauri state, registers `ui_events()`, then (once the app is set
//! up) calls `forward_events_to_ui` and `start_sampling` (keeping the returned job until exit).
//! Samples are published on the module's own bus (`sampled()`).
//!
//! With the `test-support` feature (tests only, enabled from `[dev-dependencies]`), it also
//! builds `ProcessStats` on a `/proc` fixture (`proc_fs_process_stats`).

use std::io;
#[cfg(any(test, feature = "test-support"))]
use std::path::PathBuf;
use std::sync::Arc;

use sessions::wiring::SessionHandlers;
use shared::{BroadcastEventBus, Clock, EventBus, SharedError};
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};
use terminals::wiring::TerminalHandlers;

use crate::application::commands::unwatch_resource_usage_command::UnwatchResourceUsageCommand;
use crate::application::handlers::resource_usage_handler::ResourceUsageHandler;
use crate::application::handlers::sample_resource_usage_handler::SampleResourceUsageHandler;
use crate::application::handlers::unwatch_resource_usage_handler::UnwatchResourceUsageHandler;
use crate::application::handlers::watch_resource_usage_handler::WatchResourceUsageHandler;
use crate::application::mappers::resource_detail_view::ResourceDetailView;
use crate::application::ports::resource_owners::ResourceOwners;
use crate::application::services::usage_sampler::UsageSampler;
use crate::application::services::usage_watch::UsageWatch;
use crate::domain::events::resource_usage_sampled::ResourceUsageSampled;
use crate::domain::services::process_stats::ProcessStats;
use crate::infrastructure::jobs::resource_sampling_job::ResourceSamplingJob;
#[cfg(target_os = "macos")]
use crate::infrastructure::services::libproc_process_stats::LibprocProcessStats;
use crate::infrastructure::services::module_resource_owners::ModuleResourceOwners;
#[cfg(any(not(any(target_os = "macos", windows)), test, feature = "test-support"))]
use crate::infrastructure::services::proc_fs_process_stats::ProcFsProcessStats;
#[cfg(windows)]
use crate::infrastructure::services::sysinfo_process_stats::SysinfoProcessStats;
use crate::presentation::gateways::resource_usage_changed_event::ResourceUsageChangedEvent;
use crate::presentation::gateways::resource_usage_changed_gateway;

/// The module's use cases, ready to call from entry points (Tauri commands, the sampling job).
#[derive(Clone)]
pub struct ResourceHandlers {
    pub resource_usage: ResourceUsageHandler,
    pub watch_resource_usage: WatchResourceUsageHandler,
    pub unwatch_resource_usage: UnwatchResourceUsageHandler,
    /// The sampling job's tick.
    pub sample_resource_usage: SampleResourceUsageHandler,
    watch: Arc<UsageWatch>,
    sampled: Arc<dyn EventBus<ResourceUsageSampled>>,
}

/// Every port of the module: what measures the processes, whose they are, the clock and where
/// samples are published (`ResourceHandlers::new` passes the real ones and the module's own
/// bus; the tests pass fakes).
pub struct ResourcePorts {
    pub stats: Arc<dyn ProcessStats>,
    pub owners: Arc<dyn ResourceOwners>,
    pub clock: Arc<dyn Clock>,
    pub sampled: Arc<dyn EventBus<ResourceUsageSampled>>,
}

impl ResourceHandlers {
    /// Production: the processes of the system's table, owned by the open sessions and the running
    /// terminals (their modules' handlers). Samples are published on a bus of the module's own
    /// (`sampled()`).
    pub fn new(
        sessions: SessionHandlers,
        terminals: TerminalHandlers,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self::build(ResourcePorts {
            stats: system_process_stats(),
            owners: Arc::new(ModuleResourceOwners::new(sessions, terminals)),
            clock,
            sampled: Arc::new(BroadcastEventBus::<ResourceUsageSampled>::default()),
        })
    }

    /// Builds every handler, once, on `ports`.
    pub fn build(ports: ResourcePorts) -> Self {
        let sampler = Arc::new(UsageSampler::new(
            ports.stats,
            ports.owners,
            ports.clock.clone(),
        ));
        let watch = Arc::new(UsageWatch::default());
        Self {
            resource_usage: ResourceUsageHandler::new(sampler.clone()),
            watch_resource_usage: WatchResourceUsageHandler::new(watch.clone()),
            unwatch_resource_usage: UnwatchResourceUsageHandler::new(
                watch.clone(),
                sampler.clone(),
            ),
            sample_resource_usage: SampleResourceUsageHandler::new(
                watch.clone(),
                sampler,
                ports.clock,
                ports.sampled.clone(),
            ),
            watch,
            sampled: ports.sampled,
        }
    }

    /// Where `ResourceUsageSampled` is published (subscribe to follow the samples).
    pub fn sampled(&self) -> &dyn EventBus<ResourceUsageSampled> {
        self.sampled.as_ref()
    }

    /// Samples whenever a watcher wants one, on a thread of its own, until the returned job
    /// stops (or is dropped).
    ///
    /// # Errors
    ///
    /// The OS error when the job's thread cannot be started.
    pub fn start_sampling(&self) -> io::Result<ResourceSampling> {
        ResourceSamplingJob::start(self.sample_resource_usage.clone(), self.watch.clone())
            .map(|job| ResourceSampling { job })
    }

    /// A (re)loaded page watches nothing: no sample is taken until the new page asks.
    pub fn release_page(&self) {
        for detail in [ResourceDetailView::Totals, ResourceDetailView::Full] {
            self.unwatch_resource_usage
                .handle(UnwatchResourceUsageCommand { detail });
        }
    }
}

/// The running sampling job.
pub struct ResourceSampling {
    job: ResourceSamplingJob,
}

impl ResourceSampling {
    /// Ends the job and waits for its thread (a sample under way finishes first). Idempotent.
    pub fn stop(&self) {
        self.job.stop();
    }
}

/// `ProcessStats` on a folder laid out like `/proc` (`root`), for a process `own_pid`, with the
/// given page size, clock tick rate and CPUs the app may use (`None`: every online one); tests
/// read a fixture with it.
#[cfg(any(test, feature = "test-support"))]
pub fn proc_fs_process_stats(
    root: PathBuf,
    own_pid: u32,
    page_size: u64,
    ticks_per_second: u64,
    allowed_cpus: Option<u32>,
) -> Arc<dyn ProcessStats> {
    Arc::new(ProcFsProcessStats::at(
        root,
        own_pid,
        page_size,
        ticks_per_second,
        allowed_cpus,
    ))
}

/// `ProcessStats` on the live process table, for this process: `/proc` (Linux), `libproc`
/// (macOS), `sysinfo` (Windows).
pub fn system_process_stats() -> Arc<dyn ProcessStats> {
    #[cfg(target_os = "macos")]
    let stats = LibprocProcessStats::system();
    #[cfg(windows)]
    let stats = SysinfoProcessStats::system();
    #[cfg(not(any(target_os = "macos", windows)))]
    let stats = ProcFsProcessStats::system();
    Arc::new(stats)
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![ResourceUsageChangedEvent]
}

/// Forwards `ResourceUsageSampled` from the bus to the UI. Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &ResourceHandlers,
) -> Result<(), SharedError> {
    resource_usage_changed_gateway::start(app.clone(), handlers.sampled.subscribe())
}
