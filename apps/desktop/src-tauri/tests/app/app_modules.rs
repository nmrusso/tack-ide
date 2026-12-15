//! One ordered list of modules drives the app's life: every module starts, releases a page and
//! shuts down in the list's order; a module's jobs stop before it shuts down. Driven on Tauri's
//! mock runtime with fake modules.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::sync::{Arc, Mutex, PoisonError};

use tack_ide_lib::app_module::{AppJob, AppModule, stop_job};
use tack_ide_lib::app_modules::AppModules;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{App, AppHandle, Runtime};

/// What happened, in order.
#[derive(Clone, Default)]
struct Journal(Arc<Mutex<Vec<String>>>);

impl Journal {
    fn note(&self, line: impl Into<String>) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(line.into());
    }

    fn lines(&self) -> Vec<String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// A module that notes each step of its life; its job is `FirstJob`.
struct First(Journal);

/// A module without jobs.
struct Second(Journal);

/// The job `First` keeps running while the app is up.
struct FirstJob(Journal);

impl AppJob for FirstJob {
    fn stop(&self) {
        self.0.note("first job stopped");
    }
}

impl<R: Runtime> AppModule<R> for First {
    fn start(&self, _app: &AppHandle<R>) -> Result<(), Box<dyn std::error::Error>> {
        self.0.note("first started");
        Ok(())
    }

    fn release_page(&self) {
        self.0.note("first released the page");
    }

    fn shutdown(&self) {
        self.0.note("first shut down");
    }

    fn stop_jobs(app: &AppHandle<R>) {
        stop_job::<R, FirstJob>(app);
    }
}

impl<R: Runtime> AppModule<R> for Second {
    fn start(&self, _app: &AppHandle<R>) -> Result<(), Box<dyn std::error::Error>> {
        self.0.note("second started");
        Ok(())
    }

    fn release_page(&self) {
        self.0.note("second released the page");
    }

    fn shutdown(&self) {
        self.0.note("second shut down");
    }
}

fn modules() -> AppModules<MockRuntime> {
    AppModules::new().with::<First>().with::<Second>()
}

fn app_with(journal: &Journal) -> App<MockRuntime> {
    mock_builder()
        .manage(First(journal.clone()))
        .manage(Second(journal.clone()))
        .manage(FirstJob(journal.clone()))
        .build(mock_context(noop_assets()))
        .expect("mock app builds")
}

#[test]
fn modules_start_release_the_page_and_shut_down_in_list_order() {
    let journal = Journal::default();
    let app = app_with(&journal);

    modules().start(app.handle()).expect("modules started");
    modules().release_page(app.handle());
    modules().shutdown(app.handle());

    assert_eq!(
        journal.lines(),
        [
            "first started",
            "second started",
            "first released the page",
            "second released the page",
            "first job stopped",
            "first shut down",
            "second shut down",
        ]
    );
}

#[test]
fn a_module_that_is_not_managed_is_skipped_but_its_jobs_still_stop() {
    let journal = Journal::default();
    // Only the job and the second module: the first was never built (as in some app tests).
    let app = mock_builder()
        .manage(Second(journal.clone()))
        .manage(FirstJob(journal.clone()))
        .build(mock_context(noop_assets()))
        .expect("mock app builds");

    modules().start(app.handle()).expect("modules started");
    modules().release_page(app.handle());
    modules().shutdown(app.handle());

    assert_eq!(
        journal.lines(),
        [
            "second started",
            "second released the page",
            "first job stopped",
            "second shut down",
        ]
    );
}

#[test]
fn a_list_requiring_every_module_starts_none_when_one_is_not_managed() {
    let journal = Journal::default();
    // The first module was built but never managed: it would never start nor shut down.
    let app = mock_builder()
        .manage(Second(journal.clone()))
        .build(mock_context(noop_assets()))
        .expect("mock app builds");

    let started = modules().requiring_every_module().start(app.handle());

    let error = started.expect_err("a module is missing").to_string();
    assert!(error.contains("First"), "{error}");
    assert!(!error.contains("Second"), "{error}");
    assert!(journal.lines().is_empty(), "{:?}", journal.lines());
}

#[test]
fn the_apps_modules_must_all_be_managed_to_start() {
    let app = mock_builder()
        .build(mock_context(noop_assets()))
        .expect("mock app builds");

    let started = AppModules::<MockRuntime>::of_this_app().start(app.handle());

    let error = started.expect_err("no module is managed").to_string();
    for module in [
        "ProjectHandlers",
        "SessionHandlers",
        "PullHandlers",
        "RunHandlers",
    ] {
        assert!(error.contains(module), "{module} not named: {error}");
    }
}

/// A module whose start fails.
struct Failing(Journal);

impl<R: Runtime> AppModule<R> for Failing {
    fn start(&self, _app: &AppHandle<R>) -> Result<(), Box<dyn std::error::Error>> {
        self.0.note("failing started");
        Err("no runtime".into())
    }
}

#[test]
fn a_failed_start_stops_the_start_of_the_modules_after_it() {
    let journal = Journal::default();
    let app = mock_builder()
        .manage(Failing(journal.clone()))
        .manage(Second(journal.clone()))
        .build(mock_context(noop_assets()))
        .expect("mock app builds");

    let started = AppModules::new()
        .with::<Failing>()
        .with::<Second>()
        .start(app.handle());

    assert!(started.is_err(), "the failure reaches the setup");
    assert_eq!(journal.lines(), ["failing started"]);
}
