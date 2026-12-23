//! Composition root of Tack IDE (TECHNICAL.md §3.4).
//!
//! The only place that knows every module: it builds the shared kernel (clock, the user's
//! environment), each module's handlers through its `wiring.rs` (each module owns its event
//! buses), registers them as Tauri managed state and registers every command with the
//! tauri-specta builder (`bindings`). It holds no business rules: `crates/arch-tests` scans it
//! with `composition-root-only-wires` (no use case or domain type, no layer folder, OS I/O only in
//! its adapter files).
//!
//! - `bindings`: the command registry and the export of `apps/desktop/ui/src/bindings.ts`
//!   (written on debug runs and committed; see that module).
//! - `legacy_data`: the first start after the rename moves the old build's data and webview
//!   folders to the new names, before anything opens them (first thing in `run`).
//! - `logging`: `tracing` to `~/.local/share/tack-ide/logs`. Before it, the app's data folder is
//!   made private to the user (`storage::make_app_data_private`).
//! - `app_exit`: the process exit code of a run (a failed setup included), returned through
//!   `run` so the log guard drops before the process exits.
//! - `commands`: app-level commands (`ping`, `get_storage_status`); modules bring theirs
//!   (`terminals`, `sessions`…).
//! - `database_startup`: the SQLite database (`crates/storage`), opened, backed up and migrated
//!   before any module is built; managed as state so its status reaches the UI.
//! - `instance_lock`: one app per user (backs `tauri-plugin-single-instance` up).
//! - `login_environment` / `login_shell_environment`: the user's login-shell environment,
//!   resolved off the startup path (cached for the next start); its `PATH` is where providers
//!   and language servers are looked up and the whole environment is the base of every
//!   terminal and server (a desktop launch may lack `~/.local/bin`, nvm…). On Windows, the app's
//!   own environment (`AppEnvironment`).
//! - `open_work_roots`: the folders the UI may ask modules about (open projects and their
//!   worktrees, from the Project module; sessions).
//! - `webview_reload`: what a page held is released when the app's page (re)loads (its
//!   previews close).
//! - `preview_host`: the previews of runs (child webviews of the main window, WebKit snapshots
//!   and key hook), the `runs::PreviewHost` the Runs module drives; the `preview` plugin is the
//!   one command their pages may call.
//! - `webview_authority`: the app's commands answer its own webviews only, by label.
//! - `navigation_guards`: where each webview may navigate (the app's own: the app's origin).
//! - `window_identity`: the app id of the windows, which a dock matches to the desktop entry.
//! - `window_theme`: the color a window opens in, the chosen theme's (kept from the last run).
//! - `app_menu`: the menu bar of macOS (app, Edit and Window menus; no `Cmd+W`), none on Linux.
//! - `activity`: the hook pipeline — listener on the app's socket, the activity bus and the
//!   `tack-hook` program Claude sessions report through, and the decisions the inbox sends to
//!   the hooks that wait for one; stopped on exit.
//! - `updater`: in-app updates — AppImage, macOS `.app` and Windows installer builds that carry
//!   the updater key and endpoint only; checked on startup (`update-available`), installed when
//!   the user confirms (`install_update`; on Windows the installer runs on exit), applied on the
//!   next start.
//! - `relaunch`: `restart_app` restarts after the shutdown; a relaunched process waits for the
//!   old one to be gone before the single-instance check.
//! - `app_module` / `app_modules` / `module_lifecycles`: every module's lifecycle (start,
//!   release of a (re)loaded page, shutdown), driven from one ordered list of modules.
//! - `shutdown`: no orphan processes — the terminals are killed once, when the event loop ends
//!   (closing the window, or a termination signal turned into an exit), after the live sessions
//!   are saved `Interrupted` (open, offered for restore on the next start).

pub mod activity;
pub mod app_exit;
pub mod app_lifecycle_event;
pub mod app_menu;
pub mod app_module;
pub mod app_modules;
pub mod app_state;
pub mod bindings;
pub mod commands;
pub mod database_startup;
pub mod instance_lock;
pub mod launcher_traces;
pub mod legacy_data;
pub mod logging;
pub mod login_environment;
pub mod login_shell_environment;
mod module_lifecycles;
pub mod navigation_guards;
pub mod open_work_roots;
pub mod preview_host;
pub mod relaunch;
pub mod shutdown;
pub mod updater;
pub mod webview_authority;
pub mod webview_reload;
pub mod window_identity;
pub mod window_theme;

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use agents::wiring::AgentHandlers;
use assist::wiring::AssistHandlers;
use catalog::wiring::{CatalogHandlers, CatalogHomes};
use changes::wiring::ChangesHandlers;
use documents::wiring::DocumentHandlers;
use files::wiring::FileHandlers;
use inbox::wiring::InboxHandlers;
use language::wiring::{LanguageConfig, LanguageHandlers};
use projects::wiring::ProjectHandlers;
use providers::wiring::{ProviderHandlers, codex_home};
use pulls::wiring::PullHandlers;
use resources::wiring::ResourceHandlers;
use reviews::wiring::ReviewHandlers;
use runs::wiring::{PreviewSetup, RunHandlers, RunModules};
use sessions::wiring::SessionHandlers;
use settings::GetSettingsQuery;
use settings::wiring::SettingsHandlers;
use shared::{Clock, KnownRoots, OutputFlows, ProcessEnvironment, TrustedRoots};
use storage::{Database, SqlitePool};
use tauri::{AppHandle, Manager};
use terminals::wiring::TerminalHandlers;
use workflows::wiring::WorkflowHandlers;

use crate::activity::Activity;
use crate::app_exit::AppExit;
use crate::app_modules::AppModules;
use crate::app_state::AppState;
use crate::legacy_data::LegacyDataError;
use crate::login_environment::{
    AppEnvironment, DeferredUserEnvironment, LoginEnvironment, NoLoginShell, environment_cache_path,
};
use crate::login_shell_environment::LoginShellEnvironment;
use crate::open_work_roots::OpenWorkRoots;
use crate::preview_host::ChildWebviewPreviewHost;
use crate::relaunch::Relaunch;
use crate::updater::{AppUpdates, UpdateInstaller, UpdaterSettings};

/// Builds and runs the desktop app until it exits; returns the process exit code.
///
/// Every way out returns here (no `process::exit`), so the log guard drops last and the final
/// lines, the failure's included, are on disk before the process exits. The one exception comes
/// after it: on Windows an update's installer, which ends the process once it started.
pub fn run() -> ExitCode {
    // First, before the log file, the instance lock, the database and the webview open them: the
    // old build's folders move to the new names (once).
    let legacy = legacy_data::migrate_user_data();
    // Without a log file the app still runs: the reason goes to stderr. None either when the
    // old folders could not move: nothing is written under the new names, so the next start
    // can still move them (the failure reaches stderr through the failed setup).
    let mut private_data = Ok(());
    let log_guard = if legacy.is_failed() {
        None
    } else {
        // Before anything writes in it: an older build left it readable by others.
        private_data = make_user_data_private();
        logging::init()
            .inspect_err(|error| eprintln!("tack-ide: file logging disabled: {error}"))
            .ok()
    };
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "starting");
    // Before any watcher starts: on macOS FSEvents follows at most a twelfth of it.
    login_environment::raise_open_files_limit();
    // Before Tauri starts GTK.
    window_identity::set_app_id();
    legacy.log();
    if let Err(error) = private_data {
        tracing::warn!(%error, "part of the app's data may be readable by other users");
    }
    let exit = AppExit::default();
    let code = exit.code(run_app(&exit, legacy.into_error()));
    tracing::info!(?code, "exiting");
    let installer = exit.take_installer();
    drop(log_guard);
    match installer.map(UpdateInstaller::run) {
        // On Windows the process has ended once the installer started.
        Some(Err(error)) => {
            eprintln!("tack-ide: the update's installer did not start: {error}");
            ExitCode::FAILURE
        }
        Some(Ok(())) | None => code,
    }
}

/// The app's data folder (`~/.local/share/tack-ide`) and its files, made private to the user.
/// Nothing on a platform without a data dir.
fn make_user_data_private() -> Result<(), std::io::Error> {
    dirs::data_dir().map_or(Ok(()), |data_dir| {
        storage::make_app_data_private(&storage::app_data_dir_in(&data_dir))
    })
}

/// Runs the app until its event loop ends; returns the loop's exit code.
///
/// Order matters: `tauri-plugin-single-instance` is the first plugin (a second launch hands
/// over to the running app's window and exits before anything else); the rest happens in
/// `setup`: the instance lock (the backstop), then the database and every module. A failed
/// setup is reported to `exit`, hides the windows and ends the app with code 1 (Tauri would
/// panic on it). Old folders that could not move (`legacy`) fail the setup before anything
/// else, with the reason shown in a dialog, and no configured window is created: its webview would create the new identifier's
/// folder, and the next start would keep the old one aside.
#[expect(
    clippy::large_stack_frames,
    reason = "`generate_context!` builds the embedded assets once, on the main thread"
)]
fn run_app(exit: &AppExit, legacy: Option<LegacyDataError>) -> Result<i32, tauri::Error> {
    // Restarted by `restart_app`: the old process must be gone before the single-instance check
    // and the instance lock, or this one would hand over to it and quit.
    relaunch::wait_for_previous_instance();

    let commands = bindings::specta_builder::<tauri::Wry>();
    #[cfg(debug_assertions)]
    export_bindings(&commands);
    let invoke_handler = commands.invoke_handler();
    // In-app updates: AppImage, macOS `.app` and Windows installer builds that carry the updater
    // key and endpoint.
    let update_settings = UpdaterSettings::of_this_run();
    let mut context = tauri::generate_context!();
    // The window opens in the chosen theme's color, before its page paints.
    window_theme::color_windows(context.config_mut());
    if legacy.is_some() {
        for window in &mut context.config_mut().app.windows {
            window.create = false;
        }
    }

    let builder = tauri::Builder::default()
        // First: a second launch focuses this app's window and exits.
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            tracing::info!("another launch handed over to this app");
            focus_main_window(app);
        }))
        // The UI's "Open folder…" picker (`@tauri-apps/plugin-dialog`).
        .plugin(tauri_plugin_dialog::init())
        // Links in the browser, for `open_web_page` only (http/https): the page never calls the
        // plugin, whose script would send it the clicks on links.
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        // The one command a preview's page may call (`capabilities/preview.json`): its picks.
        .plugin(runs::wiring::preview_plugin());
    // macOS: the app and Edit menus (`Cmd+Q`, `Cmd+C`/`V`/`Z` in the webview); Linux has no menu bar.
    let builder = app_menu::install(builder);
    let builder = updater::register_plugins(builder, &mut context, update_settings.as_ref());
    // The app's commands answer its own webviews only, each kept where it belongs.
    let app = webview_authority::guard(builder, invoke_handler, context.config())
        // A (re)loaded page starts over: what the previous one held is released (language
        // documents expire, watchers stop, session output channels are let go, previews
        // close). The app's own page only: a preview loading a page releases nothing.
        .on_page_load(|webview, payload| {
            if matches!(payload.event(), tauri::webview::PageLoadEvent::Started)
                && webview.label() == preview_host::MAIN
            {
                webview_reload::release_page_resources(webview.app_handle());
            }
        })
        // Its window closed while another one is open: nobody takes the output any more, and no
        // process may wait for it.
        .on_window_event(|window, event| {
            if matches!(event, tauri::WindowEvent::Destroyed)
                && window.label() == preview_host::MAIN
            {
                webview_reload::close_output_flows(window.app_handle());
            }
        })
        .setup({
            let exit = exit.clone();
            move |app| {
                if let Some(error) = legacy {
                    // The user must close the old app or move a folder: told in a dialog (no
                    // window was created), the app exits once it is dismissed.
                    exit.end_failed_setup_telling_the_user(app.handle(), &error);
                } else if let Err(error) = set_up(app, &commands, update_settings.as_ref()) {
                    // Its windows exist already: hidden, so none looks usable while it exits.
                    exit.end_failed_setup(app.handle(), error.as_ref());
                }
                Ok(())
            }
        })
        .build(context)?;

    let exit = exit.clone();
    Ok(app.run_return(move |handle, event| {
        if let Some(installer) = shutdown::on_run_event(handle, &event) {
            exit.install_after_run(installer);
        }
    }))
}

/// The app's setup: the instance lock (the backstop of the single-instance plugin, before the
/// database opens), then every module. Another instance holding the lock fails it.
fn set_up(
    app: &tauri::App,
    commands: &tauri_specta::Builder<tauri::Wry>,
    update_settings: Option<&UpdaterSettings>,
) -> Result<(), Box<dyn std::error::Error>> {
    let lock = match instance_lock::default_lock_path() {
        Some(path) => match instance_lock::InstanceLock::acquire(&path) {
            Ok(lock) => Some(lock),
            Err(error @ instance_lock::InstanceLockError::HeldByAnotherInstance(_)) => {
                tracing::error!(%error, "this launch exits: one app per user");
                return Err(error.into());
            }
            Err(error) => {
                tracing::warn!(%error, "running without the instance lock");
                None
            }
        },
        None => None,
    };
    if let Some(lock) = lock {
        app.manage(lock);
    }
    if let Some(relaunch) = Relaunch::of_this_process() {
        app.manage(relaunch);
    }
    build_modules(app)?;
    app.manage(AppUpdates::of_app(app.handle(), update_settings));
    commands.mount_events(app)?;
    start_modules(app)?;
    updater::check_on_startup(app.handle());
    request_exit_on_termination_signals(app.handle().clone());
    app.state::<AppState>().publish_started();
    tracing::info!("started");
    Ok(())
}

/// What every module is built from: the database's pool, the app's clock, Settings and the
/// user's login-shell environment.
struct Kernel {
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
    settings: SettingsHandlers,
    /// The environment every process starts from, as it is when the process starts.
    environment: Arc<dyn ProcessEnvironment>,
    /// The same environment as known at startup (cached from the previous run, or the app's).
    environment_now: Arc<[(String, String)]>,
}

impl Kernel {
    /// Settings first: the shell of Settings → General is the one whose login environment every
    /// process starts from (a change applies on the next start).
    fn new(database: &Database, clock: Arc<dyn Clock>) -> Self {
        let pool = database.pool().clone();
        let settings = SettingsHandlers::new(pool.clone());
        let configured_shell = settings
            .get_settings
            .handle(GetSettingsQuery {})
            .inspect_err(|error| tracing::warn!(%error, "settings unreadable at startup; defaults"))
            .ok()
            .and_then(|settings| settings.general.shell);
        let deferred = user_environment(configured_shell);
        Self {
            pool,
            clock,
            settings,
            environment_now: deferred.known_now(),
            environment: deferred,
        }
    }
}

/// The user's login-shell environment (of `configured_shell` when set), resolved off the
/// startup path: the login shell may take seconds. Until it answers, processes get the
/// environment it gave last time (cached), or wait for it (bounded).
///
/// On Windows no login shell sets the environment up: it is the app's own (`AppEnvironment`),
/// whatever shell Settings names (that one is the terminals' only).
fn user_environment(configured_shell: Option<String>) -> Arc<DeferredUserEnvironment> {
    let login_shell: Arc<dyn LoginEnvironment> = if cfg!(windows) {
        Arc::new(AppEnvironment)
    } else {
        match configured_shell {
            Some(shell) => Arc::new(LoginShellEnvironment::new(
                shell,
                LoginShellEnvironment::TIMEOUT,
            )),
            None => match LoginShellEnvironment::of_user(LoginShellEnvironment::TIMEOUT) {
                Some(login_shell) => Arc::new(login_shell),
                None => Arc::new(NoLoginShell),
            },
        }
    };
    DeferredUserEnvironment::start(
        login_shell,
        environment_cache_path(),
        DeferredUserEnvironment::FIRST_WAIT,
    )
}

/// The database and every module, managed as state. Each module owns its buses; the modules
/// that react to another one's events subscribe to them when they start (`AppModules`).
///
/// Fails when there is no private folder for the previews' files.
fn build_modules(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // Before any module is built: backup → migrate → downgrade guard. Repositories take
    // `database.pool()`; it only accepts writes when the startup was `Ready`.
    let database = database_startup::open_database();
    let app_state = AppState::new();
    let kernel = Kernel::new(&database, app_state.clock.clone());
    // How much of each output channel the page has not taken yet (`acknowledge_output`).
    app.manage(OutputFlows::default());
    app.manage(app_state);
    app.manage(database);
    // Projects and sessions load what the previous run saved (blocking, once): the projects
    // that were open are open again; its open sessions are back without a terminal. A new
    // project takes the default worktree mode of Settings.
    let projects = ProjectHandlers::new(kernel.pool.clone(), kernel.clock.clone())
        .reading_defaults_from(&kernel.settings);
    let activity = Activity::start(kernel.clock.clone());
    let providers = provider_module(&kernel, &activity);
    // Plain terminals run the shell of Settings → General when set (read at each spawn).
    let terminals = TerminalHandlers::new(kernel.environment.clone(), &kernel.settings);
    let sessions = SessionHandlers::new(
        kernel.pool.clone(),
        &projects,
        &providers,
        &terminals,
        &kernel.settings,
        kernel.clock.clone(),
    );
    // The UI may only ask about the open projects' folders (every worktree of their
    // repositories included) and the open sessions'.
    let known_roots: Arc<dyn KnownRoots> =
        Arc::new(OpenWorkRoots::new(projects.clone(), sessions.clone()));
    // Opening a folder is not trusting it: what runs the folder's own code by itself (language
    // servers that build it, the assistant's project context, the filter drivers of its git
    // config) needs its project trusted.
    let trusted_roots = projects.trusted_roots();
    let agents = agent_module(&kernel, &sessions, &projects);
    manage_pull_module(app, &kernel, &sessions, &agents, &known_roots);
    manage_assist_module(app, &kernel, &known_roots, &trusted_roots);
    manage_inbox_module(app, &kernel, &agents, &sessions, &activity);
    manage_language_module(app, &kernel, &known_roots, &trusted_roots);
    manage_review_module(app, &kernel, &sessions, &agents);
    let preview_files = preview_host::preview_files_dir()?;
    manage_run_module(app, &kernel, &terminals, &sessions, &agents, preview_files);
    let files = manage_file_modules(app, &kernel, &projects, &known_roots, &trusted_roots);
    manage_document_module(app, &kernel, &sessions, &agents, &files);
    manage_resource_module(app, &kernel, &sessions, &terminals);
    app.manage(projects);
    app.manage(providers);
    app.manage(terminals);
    app.manage(sessions);
    app.manage(kernel.settings);
    app.manage(activity);
    app.manage(agents);
    Ok(())
}

/// Providers are found on the login-shell PATH, and Claude's conversations in the folder that
/// environment names (`$CLAUDE_CONFIG_DIR`, `~/.claude`). Codex chooses its own session ids: they are
/// read from its rollout files, and its models from its own cache (both under `$CODEX_HOME`,
/// `~/.codex`; the environment known at startup). Sessions report through the activity hook when it is up.
fn provider_module(kernel: &Kernel, activity: &Activity) -> ProviderHandlers {
    ProviderHandlers::new(
        kernel.environment.clone(),
        codex_home(&kernel.environment_now),
        activity.hook(),
    )
}

/// Subagents of every session (hooks → runs, stall job, transcripts); their tool calls are
/// attributed to the worktrees of their session's project; the stall thresholds are those of
/// Settings (read on every check).
fn agent_module(
    kernel: &Kernel,
    sessions: &SessionHandlers,
    projects: &ProjectHandlers,
) -> AgentHandlers {
    AgentHandlers::new(
        sessions.clone(),
        projects.clone(),
        &kernel.settings,
        kernel.clock.clone(),
    )
}

/// Pull requests of the branches sessions and subagents work on, through the user's `gh`
/// (found on the login-shell PATH, like the providers).
fn manage_pull_module(
    app: &tauri::App,
    kernel: &Kernel,
    sessions: &SessionHandlers,
    agents: &AgentHandlers,
    known_roots: &Arc<dyn KnownRoots>,
) {
    let pulls = PullHandlers::new(
        sessions.clone(),
        agents.clone(),
        kernel.environment.clone(),
        kernel.clock.clone(),
    );
    pulls.restrict_roots_to(known_roots.clone());
    app.manage(pulls);
}

/// The editor's code assistant runs the user's `claude` / `codex` (found on the login-shell
/// PATH, run with that environment), with Settings → Assistant read on every request; the
/// project's context loads in trusted folders only.
fn manage_assist_module(
    app: &tauri::App,
    kernel: &Kernel,
    known_roots: &Arc<dyn KnownRoots>,
    trusted_roots: &Arc<dyn TrustedRoots>,
) {
    let assist = AssistHandlers::new(
        kernel.environment.clone(),
        &kernel.settings,
        trusted_roots.clone(),
    );
    assist.restrict_roots_to(known_roots.clone());
    app.manage(assist);
}

/// Everything waiting for the user (permission requests, questions, plans of every session and
/// subagent), answered through the hooks that wait on the activity listener.
fn manage_inbox_module(
    app: &tauri::App,
    kernel: &Kernel,
    agents: &AgentHandlers,
    sessions: &SessionHandlers,
    activity: &Activity,
) {
    app.manage(InboxHandlers::new(
        agents.clone(),
        sessions.clone(),
        activity.decisions(),
        kernel.clock.clone(),
    ));
}

/// Language servers run with the user's login-shell environment and are found on its PATH (a
/// desktop launch misses ~/.cargo/bin, ~/.local/bin, nvm's node…). The idle grace and the
/// language → server overrides are those of Settings (read on every use). Servers that run
/// workspace code start in trusted folders only.
fn manage_language_module(
    app: &tauri::App,
    kernel: &Kernel,
    known_roots: &Arc<dyn KnownRoots>,
    trusted_roots: &Arc<dyn TrustedRoots>,
) {
    let language = LanguageHandlers::with_process_environment(
        kernel.clock.clone(),
        LanguageConfig::default(),
        kernel.environment.clone(),
        trusted_roots.clone(),
    )
    .reading_settings_from(&kernel.settings);
    language.restrict_roots_to(known_roots.clone());
    app.manage(language);
}

/// Review comments on diffs, saved in the database, sent to the sessions (a subagent's through
/// its parent session, named from the Agents module).
fn manage_review_module(
    app: &tauri::App,
    kernel: &Kernel,
    sessions: &SessionHandlers,
    agents: &AgentHandlers,
) {
    app.manage(ReviewHandlers::new(
        kernel.pool.clone(),
        sessions,
        agents,
        kernel.clock.clone(),
    ));
}

/// Runs of the projects' programs (plain terminals of their sessions; configurations saved in
/// the database) and their previews: child webviews of the main window, never on the app's own
/// dev origin, their profiles and snapshots in `preview_files`.
fn manage_run_module(
    app: &tauri::App,
    kernel: &Kernel,
    terminals: &TerminalHandlers,
    sessions: &SessionHandlers,
    agents: &AgentHandlers,
    preview_files: PathBuf,
) {
    let app_port = app
        .config()
        .build
        .dev_url
        .as_ref()
        .and_then(tauri::Url::port_or_known_default);
    let handle = app.handle().clone();
    app.manage(RunHandlers::new(
        kernel.pool.clone(),
        RunModules {
            terminals,
            sessions,
            agents,
        },
        PreviewSetup {
            host: Box::new(move |previews| {
                Arc::new(ChildWebviewPreviewHost::new(handle, previews))
            }),
            files_dir: preview_files,
            refused_ports: app_port.into_iter().collect(),
        },
        kernel.clock.clone(),
    ));
}

/// The file tree, the changes of the shown worktrees, the artifacts and the catalog: one watch
/// per folder for the modules that follow some entries of it (artifacts, catalog). The filter
/// drivers a repository names run in trusted folders only.
fn manage_file_modules(
    app: &tauri::App,
    kernel: &Kernel,
    projects: &ProjectHandlers,
    known_roots: &Arc<dyn KnownRoots>,
    trusted_roots: &Arc<dyn TrustedRoots>,
) -> FileHandlers {
    let files = FileHandlers::new();
    files.restrict_roots_to(known_roots.clone());
    app.manage(files.clone());
    let changes = ChangesHandlers::new(trusted_roots.clone());
    changes.restrict_roots_to(known_roots.clone());
    app.manage(changes);
    let entry_watcher = files::wiring::entry_watcher();
    // Artifacts: the workflow set per project is stored in the app's database; a working tree's
    // project (and its worktrees) come from the Project module.
    let workflows =
        WorkflowHandlers::new(kernel.pool.clone(), projects.clone(), entry_watcher.clone());
    workflows.restrict_roots_to(known_roots.clone());
    app.manage(workflows);
    // The skills, commands and agents of `~/.claude` (or `$CLAUDE_CONFIG_DIR`), the enabled
    // plugins, `~/.codex` (or `$CODEX_HOME`) and each working tree's own.
    let catalog = CatalogHandlers::new(entry_watcher, CatalogHomes::from_env());
    catalog.restrict_roots_to(known_roots.clone());
    app.manage(catalog);
    files
}

/// The documents of each session, saved in the database: read, followed and shown in their folder
/// through the Files module, a subagent's paths from where the Agents module says it works.
fn manage_document_module(
    app: &tauri::App,
    kernel: &Kernel,
    sessions: &SessionHandlers,
    agents: &AgentHandlers,
    files: &FileHandlers,
) {
    app.manage(DocumentHandlers::new(
        kernel.pool.clone(),
        sessions,
        agents,
        files,
        dirs::home_dir(),
        kernel.clock.clone(),
    ));
}

/// The CPU and memory of each session's and terminal's process tree and of the app itself
/// (`/proc`), sampled only while the UI watches.
fn manage_resource_module(
    app: &tauri::App,
    kernel: &Kernel,
    sessions: &SessionHandlers,
    terminals: &TerminalHandlers,
) {
    app.manage(ResourceHandlers::new(
        sessions.clone(),
        terminals.clone(),
        kernel.clock.clone(),
    ));
}

/// Every module's event handlers, jobs and forwarding of events to the UI, in the modules'
/// order (`AppModules`). After `mount_events`.
fn start_modules(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // The one runtime entry of the app: every module's subscribers (`spawn_subscriber`) start on
    // the current runtime, Tauri's, and fail with `NoAsyncRuntime` outside one.
    let runtime = tauri::async_runtime::handle();
    let _runtime = runtime.inner().enter();
    // OS notifications (sessions needing the user, silent subagents): the plugin must be
    // registered before a module listens to notification clicks.
    app.handle().plugin(tauri_plugin_notification::init())?;
    AppModules::of_this_app().start(app.handle())
}

/// Brings the main window to the front (a second launch asked for the app). A window, not a
/// webview window: with a preview open, it holds several webviews.
fn focus_main_window<R: tauri::Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_window(preview_host::MAIN) {
        window.unminimize().ok();
        window.show().ok();
        if let Err(error) = window.set_focus() {
            tracing::warn!(%error, "cannot focus the main window");
        }
    }
}

/// SIGTERM/SIGINT/SIGHUP skip `RunEvent::Exit`: turn them into a regular exit.
#[cfg(unix)]
fn request_exit_on_termination_signals(handle: AppHandle) {
    if let Err(error) = shutdown::exit_on_termination_signals(move |_| handle.exit(0)) {
        tracing::error!(%error, "cannot handle termination signals");
    }
}

#[cfg(not(unix))]
fn request_exit_on_termination_signals(_handle: AppHandle) {}

#[cfg(debug_assertions)]
fn export_bindings(commands: &tauri_specta::Builder<tauri::Wry>) {
    let path = bindings::bindings_path();
    match bindings::export_bindings(commands, &path) {
        Ok(()) => tracing::debug!(path = %path.display(), "bindings exported"),
        Err(error) => tracing::error!(%error, path = %path.display(), "bindings export failed"),
    }
}
