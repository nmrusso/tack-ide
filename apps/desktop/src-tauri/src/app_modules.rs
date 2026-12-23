//! The app's modules in one ordered list (`of_this_app`): it drives their start (setup), the
//! release of a (re)loaded page and the shutdown (exit), each in list order. Adding a module is
//! one entry here (plus its `AppModule` impl and its commands group in `bindings`).
//!
//! A module is the managed state its commands use. The app's list requires every module to be
//! managed: one built but not managed (a forgotten `app.manage`) would never start nor shut
//! down, so the start fails naming it. A list built with `new` (tests) skips a module that is
//! not managed; at shutdown and on a page load every list skips it (an app whose setup failed
//! has nothing to stop), though the jobs it would have kept still stop.

use agents::wiring::AgentHandlers;
use assist::wiring::AssistHandlers;
use catalog::wiring::CatalogHandlers;
use changes::wiring::ChangesHandlers;
use documents::wiring::DocumentHandlers;
use files::wiring::FileHandlers;
use inbox::wiring::InboxHandlers;
use language::wiring::LanguageHandlers;
use projects::wiring::ProjectHandlers;
use providers::wiring::ProviderHandlers;
use pulls::wiring::PullHandlers;
use resources::wiring::ResourceHandlers;
use reviews::wiring::ReviewHandlers;
use runs::wiring::RunHandlers;
use sessions::wiring::SessionHandlers;
use settings::wiring::SettingsHandlers;
use tauri::{AppHandle, Manager, Runtime};
use terminals::wiring::TerminalHandlers;
use workflows::wiring::WorkflowHandlers;

use crate::app_module::{AppModule, StartResult};

/// Modules in the order they start, release a page and shut down.
pub struct AppModules<R: Runtime> {
    modules: Vec<Entry<R>>,
    /// `start` fails when a module is not managed (`requiring_every_module`).
    every_module_required: bool,
}

/// One module's steps, bound to its managed type.
struct Entry<R: Runtime> {
    /// Its managed type's name (`start`'s error).
    name: &'static str,
    is_managed: fn(&AppHandle<R>) -> bool,
    start: fn(&AppHandle<R>) -> StartResult,
    release_page: fn(&AppHandle<R>),
    shutdown: fn(&AppHandle<R>),
}

impl<R: Runtime> AppModules<R> {
    /// No module yet; a module that is not managed is skipped (`requiring_every_module`).
    pub fn new() -> Self {
        Self {
            modules: Vec::new(),
            every_module_required: false,
        }
    }

    /// The app's modules. Order matters at exit: the sessions are saved `Interrupted` before
    /// the terminals are killed, so the exits of those kills change nothing.
    pub fn of_this_app() -> Self {
        Self::new()
            .with::<ProjectHandlers>()
            .with::<SessionHandlers>()
            .with::<TerminalHandlers>()
            .with::<ProviderHandlers>()
            .with::<LanguageHandlers>()
            .with::<AgentHandlers>()
            .with::<InboxHandlers>()
            .with::<SettingsHandlers>()
            .with::<FileHandlers>()
            .with::<ChangesHandlers>()
            .with::<WorkflowHandlers>()
            .with::<ReviewHandlers>()
            .with::<PullHandlers>()
            .with::<CatalogHandlers>()
            .with::<AssistHandlers>()
            .with::<ResourceHandlers>()
            .with::<RunHandlers>()
            .with::<DocumentHandlers>()
            .requiring_every_module()
    }

    /// Every module listed must be managed: `start` fails, starting none, when one is not.
    #[must_use]
    pub fn requiring_every_module(mut self) -> Self {
        self.every_module_required = true;
        self
    }

    /// `M` after the modules already listed.
    #[must_use]
    pub fn with<M: AppModule<R>>(mut self) -> Self {
        self.modules.push(Entry {
            name: std::any::type_name::<M>(),
            is_managed: is_managed::<R, M>,
            start: start::<R, M>,
            release_page: release_page::<R, M>,
            shutdown: shutdown::<R, M>,
        });
        self
    }

    /// Starts every module, in order; the first failure ends the start.
    ///
    /// # Errors
    ///
    /// The modules that are not managed, when every module is required (none started); else
    /// the first module's start that failed.
    pub fn start(&self, app: &AppHandle<R>) -> StartResult {
        if self.every_module_required {
            let missing: Vec<&str> = self
                .modules
                .iter()
                .filter(|module| !(module.is_managed)(app))
                .map(|module| module.name)
                .collect();
            if !missing.is_empty() {
                return Err(format!(
                    "modules not managed (each is built and `app.manage`d in `build_modules`): {}",
                    missing.join(", ")
                )
                .into());
            }
        }
        self.modules
            .iter()
            .try_for_each(|module| (module.start)(app))
    }

    /// Every module releases what the page held, in order.
    pub fn release_page(&self, app: &AppHandle<R>) {
        for module in &self.modules {
            (module.release_page)(app);
        }
    }

    /// Every module stops its jobs, then shuts down, in order. Blocking.
    pub fn shutdown(&self, app: &AppHandle<R>) {
        for module in &self.modules {
            (module.shutdown)(app);
        }
    }
}

impl<R: Runtime> Default for AppModules<R> {
    fn default() -> Self {
        Self::new()
    }
}

fn is_managed<R: Runtime, M: AppModule<R>>(app: &AppHandle<R>) -> bool {
    app.try_state::<M>().is_some()
}

fn start<R: Runtime, M: AppModule<R>>(app: &AppHandle<R>) -> StartResult {
    app.try_state::<M>()
        .map_or(Ok(()), |module| module.start(app))
}

fn release_page<R: Runtime, M: AppModule<R>>(app: &AppHandle<R>) {
    if let Some(module) = app.try_state::<M>() {
        module.release_page();
    }
}

fn shutdown<R: Runtime, M: AppModule<R>>(app: &AppHandle<R>) {
    M::stop_jobs(app);
    if let Some(module) = app.try_state::<M>() {
        module.shutdown();
    }
}
