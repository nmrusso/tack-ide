//! No job outlives the app: the exit (`RunEvent::Exit`, the app's list of modules) stops the
//! jobs every module keeps as managed state — the sessions' output tracking and location
//! polling, the subagent stall detection, the pull request polling, the unused language server
//! check and the resource sampling. Driven on Tauri's mock runtime, the app kept alive past the
//! exit: a job stopped only when the app's state drops would still run.
//!
//! A test binary of its own (not in `app/`): it counts this process's threads by name, which
//! other tests' jobs would add to.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::fs;
use std::sync::Arc;
use std::time::Duration;

use agents::wiring::AgentHandlers;
use language::wiring::{LanguageConfig, LanguageHandlers};
use projects::wiring::ProjectHandlers;
use providers::wiring::ProviderHandlers;
use pulls::wiring::PullHandlers;
use resources::wiring::ResourceHandlers;
use sessions::wiring::SessionHandlers;
use settings::wiring::SettingsHandlers;
use shared::{Clock, FixedProcessEnvironment, ProcessEnvironment, SystemClock};
use tack_ide_lib::shutdown::on_run_event;
use tauri::RunEvent;
use tauri::test::{mock_builder, mock_context, noop_assets};
use terminals::wiring::TerminalHandlers;
use test_support::{TIMEOUT, eventually, scratch_dir, trusting_everything};

/// Longer than the test: no job runs a second tick on its own.
const HOUR: Duration = Duration::from_secs(3_600);

/// Each job's thread name (as `/proc` keeps it: 15 bytes).
const JOB_THREADS: [&str; 6] = [
    "session-output",
    "session-locatio",
    "agents-stall-de",
    "pulls-polling",
    "lsp-unused-job",
    "resource-sampli",
];

/// How many threads of this process have a name starting with `prefix`.
fn threads_named(prefix: &str) -> usize {
    fs::read_dir("/proc/self/task")
        .expect("this process's threads")
        .filter_map(Result::ok)
        .filter_map(|task| fs::read_to_string(task.path().join("comm")).ok())
        .filter(|name| name.trim_end().starts_with(prefix))
        .count()
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts threads in /proc, Linux only"
)]
#[test]
fn the_exit_stops_every_modules_jobs() {
    let scratch = scratch_dir();
    let root = scratch.path();
    let database = tauri::async_runtime::block_on(storage::Database::open(&root.join("state.db")));
    let pool = database.pool().clone();
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    // An empty folder as the login PATH: no job ever finds a real CLI (`gh`, `claude`…).
    let environment: Arc<dyn ProcessEnvironment> = Arc::new(FixedProcessEnvironment::new(vec![(
        "PATH".to_owned(),
        root.join("bin").display().to_string(),
    )]));
    let settings = SettingsHandlers::in_memory();
    let projects = ProjectHandlers::new(pool.clone(), clock.clone());
    let providers = ProviderHandlers::new(environment.clone(), None, None);
    let terminals = TerminalHandlers::new(environment.clone(), &settings);
    let sessions = SessionHandlers::new(
        pool,
        &projects,
        &providers,
        &terminals,
        &settings,
        clock.clone(),
    );
    let agents = AgentHandlers::new(sessions.clone(), projects, &settings, clock.clone());
    let pulls = PullHandlers::new(
        sessions.clone(),
        agents.clone(),
        environment.clone(),
        clock.clone(),
    );
    let language = LanguageHandlers::with_process_environment(
        clock.clone(),
        LanguageConfig::default(),
        environment,
        trusting_everything(),
    );
    let resources = ResourceHandlers::new(sessions.clone(), terminals, clock);
    // Only the jobs, as `start` keeps them: the modules' own shutdown is not what is tested.
    let app = mock_builder()
        .manage(
            sessions
                .start_output_tracking(HOUR)
                .expect("output tracking"),
        )
        .manage(
            sessions
                .start_location_polling(HOUR)
                .expect("location polling"),
        )
        .manage(agents.start_stall_detection(HOUR).expect("stall detection"))
        .manage(pulls.start_polling(HOUR).expect("pull request polling"))
        .manage(
            language
                .start_unused_server_check()
                .expect("unused server check"),
        )
        .manage(resources.start_sampling().expect("resource sampling"))
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    // A thread names itself once it runs: wait for the names rather than read them at once.
    for job in JOB_THREADS {
        assert!(
            eventually(TIMEOUT, || threads_named(job) == 1),
            "{job} never started"
        );
    }

    on_run_event(app.handle(), &RunEvent::Exit);

    // A stopped thread leaves `/proc` a moment after it ends; the app (and the jobs it manages)
    // is still alive.
    for job in JOB_THREADS {
        assert!(
            eventually(TIMEOUT, || threads_named(job) == 0),
            "{job} still ran after the exit"
        );
    }
    drop(app);
    tauri::async_runtime::block_on(database.close());
}
