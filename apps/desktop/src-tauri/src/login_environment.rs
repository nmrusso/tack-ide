//! The environment processes started for the user get: the one their login shell sets up.
//!
//! An app launched from the desktop (not a terminal) inherits a minimal environment that may
//! lack what the user's shell profile adds — `~/.local/bin` (where `claude` installs) or nvm's
//! `node` on `PATH`. The composition root resolves the login shell's environment (behind the
//! `LoginEnvironment` port) off the startup path (`DeferredUserEnvironment`) and uses it for the
//! providers' and language servers' search path and as the base environment of every terminal
//! and server. Until it resolves (and when it fails), the app's own environment is used with the
//! last one resolved (cached in the data dir) laid over it; with none cached, a process waits
//! for it (`FIRST_WAIT`), then gets the app's own environment with the folders CLIs are usually
//! installed in (`usual_bin_folders`) added to its `PATH`. Only the search paths and locale are
//! cached (`is_cacheable`): never what may be a secret.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use process::{
    raise_open_files_limit as raise_limit, usual_bin_folders, without_mounted_app_images,
};
use shared::{ProcessEnvironment, is_same_variable, variable_value};
use storage::create_private_dir;

use crate::launcher_traces::without_launcher_traces;

/// Raises the app's own limit of open files where a desktop launch leaves it low (macOS: 256 for
/// an app opened from Finder), which FSEvents watches count against and every process started
/// for the user inherits (`process::raise_open_files_limit`). Logs the limit in effect.
pub fn raise_open_files_limit() {
    if let Some(limit) = raise_limit() {
        tracing::info!(limit, "open files limit");
    }
}

/// Port: the variables the user's login shell sets up. Blocking, bounded by a timeout.
pub trait LoginEnvironment: Send + Sync {
    fn variables(&self) -> Result<Vec<(String, String)>, LoginEnvironmentError>;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LoginEnvironmentError {
    #[error("the login shell did not finish within {timeout:?}")]
    TimedOut { timeout: Duration },
    #[error("the login shell failed: {0}")]
    Failed(String),
}

/// The user's environment, resolved once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserEnvironment {
    variables: Vec<(String, String)>,
}

impl UserEnvironment {
    pub fn new(variables: Vec<(String, String)>) -> Self {
        Self { variables }
    }

    /// The login shell's environment from `source`, or the app's own when that fails.
    pub fn resolve(source: &dyn LoginEnvironment) -> Self {
        match source.variables() {
            Ok(variables) => {
                tracing::info!(
                    variables = variables.len(),
                    "login shell environment resolved"
                );
                Self { variables }
            }
            Err(error) => {
                tracing::warn!(%error, "login shell environment unavailable; using the app's");
                Self::of_this_process()
            }
        }
    }

    /// The app's own environment, without what the tools that started it left there
    /// (`launcher_traces`). Variables that are not valid UTF-8 are left out.
    pub fn of_this_process() -> Self {
        let variables = std::env::vars_os()
            .filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?)))
            .collect();
        let app = std::env::current_exe().ok();
        Self {
            variables: without_launcher_traces(variables, app.as_deref().and_then(Path::parent)),
        }
    }

    pub fn variables(&self) -> &[(String, String)] {
        &self.variables
    }

    /// The value of `name` (its last one; on Windows whatever the case of its name).
    pub fn get(&self, name: &str) -> Option<&str> {
        variable_value(&self.variables, name)
    }

    /// Its `PATH` (empty when unset; `Path` on Windows).
    pub fn path(&self) -> &str {
        self.get("PATH").unwrap_or_default()
    }
}

/// The user's environment on Windows, where no login shell sets it up: Explorer starts every
/// app with the user's variables (their `Path` included, as a new terminal gets it), so it is
/// the app's own ([`UserEnvironment::of_this_process`]), with the folders CLIs are usually
/// installed in (`usual_bin_folders`: npm's, Claude Code's own…) after the ones on its `PATH`.
/// Never fails.
pub struct AppEnvironment;

impl LoginEnvironment for AppEnvironment {
    fn variables(&self) -> Result<Vec<(String, String)>, LoginEnvironmentError> {
        Ok(with_usual_bin_folders(
            UserEnvironment::of_this_process().variables,
        ))
    }
}

/// No login shell to ask (no `$SHELL`, and the user's account names none): the fallback is used.
pub struct NoLoginShell;

impl LoginEnvironment for NoLoginShell {
    fn variables(&self) -> Result<Vec<(String, String)>, LoginEnvironmentError> {
        Err(LoginEnvironmentError::Failed(
            "no login shell: $SHELL is not set and the account names none".to_owned(),
        ))
    }
}

/// `<data_dir>/tack-ide/login-environment.json`: the allow-listed part (`is_cacheable`)
/// of the last login-shell environment resolved, private to the user.
pub fn environment_cache_path_in(data_dir: &Path) -> PathBuf {
    data_dir.join("tack-ide").join("login-environment.json")
}

/// The cache in the user's data dir; `None` without one: nothing is cached then (in a shared
/// folder, another user could put a cache there for the app to read).
pub fn environment_cache_path() -> Option<PathBuf> {
    dirs::data_dir().map(|data_dir| environment_cache_path_in(&data_dir))
}

/// The user's login-shell environment, resolved on a background thread from startup on.
///
/// Read (`ProcessEnvironment`) when a process starts: the resolved environment once there is
/// one; before that, at once, the app's own with the variables cached by a previous run laid
/// over it; with no cache, it waits until the login shell answers or `wait_bound` passes since
/// startup, then uses the app's own with the usual folders of CLIs added to its `PATH`.
pub struct DeferredUserEnvironment {
    state: Mutex<DeferredState>,
    settled: Condvar,
    /// When a process stops waiting for the login shell.
    give_up_at: Instant,
    /// Used before it resolves and when it fails: the app's own environment with the cached
    /// variables laid over it (without a cache, the usual folders of CLIs on its `PATH`), so nothing the app inherited (`USER`,
    /// `DISPLAY`, `DBUS_SESSION_BUS_ADDRESS`, `SSH_AUTH_SOCK`, API keys) is lost.
    fallback: Arc<[(String, String)]>,
    has_cache: bool,
}

struct DeferredState {
    resolved: Option<Arc<[(String, String)]>>,
    settled: bool,
}

impl DeferredUserEnvironment {
    /// How long, from startup, a process may wait for the login shell when none was ever
    /// cached: what the user sees (the provider list, the first terminal) is held up no longer
    /// than this. A slower shell is still read, and used by what starts after it answers.
    pub const FIRST_WAIT: Duration = Duration::from_secs(3);

    /// [`start_over`](Self::start_over) this process's own environment.
    pub fn start(
        source: Arc<dyn LoginEnvironment>,
        cache_path: Option<PathBuf>,
        wait_bound: Duration,
    ) -> Arc<Self> {
        Self::start_over(
            UserEnvironment::of_this_process(),
            source,
            cache_path,
            wait_bound,
        )
    }

    /// Starts resolving `source` on a background thread (the result is cached at `cache_path`,
    /// when there is one) and returns at once. Processes wait for it at most `wait_bound` from
    /// now, then get `own`, the app's environment.
    pub fn start_over(
        own: UserEnvironment,
        source: Arc<dyn LoginEnvironment>,
        cache_path: Option<PathBuf>,
        wait_bound: Duration,
    ) -> Arc<Self> {
        let cached = cache_path.as_deref().and_then(read_cache);
        let has_cache = cached.is_some();
        let fallback = match cached {
            Some(cached) => overlaid(own.variables, cached),
            None => with_usual_bin_folders(own.variables),
        };
        let environment = Arc::new(Self {
            state: Mutex::new(DeferredState {
                resolved: None,
                settled: false,
            }),
            settled: Condvar::new(),
            give_up_at: Instant::now() + wait_bound,
            has_cache,
            fallback: fallback.into(),
        });
        if environment.has_cache {
            tracing::info!(
                "using the login shell environment cached by the last run until it is refreshed"
            );
        }
        let resolving = environment.clone();
        let spawned = thread::Builder::new()
            .name("login-environment".to_owned())
            .spawn(move || {
                let started = Instant::now();
                let outcome = source.variables();
                let took_ms = started.elapsed().as_millis();
                match outcome {
                    Ok(variables) => {
                        tracing::info!(took_ms, variables = variables.len(), "login shell environment resolved");
                        let cacheable: Vec<(String, String)> = variables
                            .iter()
                            .filter(|(name, value)| is_cacheable(name, value))
                            .cloned()
                            .collect();
                        if let Some(cache_path) = cache_path
                            && let Err(error) = write_cache(&cache_path, &cacheable)
                        {
                            tracing::warn!(%error, path = %cache_path.display(), "login shell environment not cached");
                        }
                        resolving.settle(Some(variables.into()));
                    }
                    Err(error) => {
                        let using = if resolving.has_cache { "the cached one" } else { "the app's, with the usual folders of programs" };
                        tracing::warn!(took_ms, %error, using, "login shell environment unavailable");
                        resolving.settle(None);
                    }
                }
            });
        if let Err(error) = spawned {
            tracing::warn!(%error, "cannot resolve the login shell environment; using the fallback");
            environment.settle(None);
        }
        environment
    }

    /// What it is now, without waiting: the resolved environment, else the fallback (the app's
    /// own, with the cache laid over it).
    pub fn known_now(&self) -> Arc<[(String, String)]> {
        self.lock()
            .resolved
            .clone()
            .unwrap_or_else(|| self.fallback.clone())
    }

    fn lock(&self) -> MutexGuard<'_, DeferredState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn settle(&self, resolved: Option<Arc<[(String, String)]>>) {
        let mut state = self.lock();
        state.resolved = resolved;
        state.settled = true;
        self.settled.notify_all();
    }
}

impl ProcessEnvironment for DeferredUserEnvironment {
    fn variables(&self) -> Arc<[(String, String)]> {
        let mut state = self.lock();
        if let Some(resolved) = &state.resolved {
            return resolved.clone();
        }
        if !self.has_cache {
            while !state.settled {
                let left = self.give_up_at.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    break;
                }
                state = self
                    .settled
                    .wait_timeout(state, left)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
            }
            if let Some(resolved) = &state.resolved {
                return resolved.clone();
            }
        }
        self.fallback.clone()
    }
}

/// `base` with each of `over` replacing the variable of the same name (or added after them).
fn overlaid(base: Vec<(String, String)>, over: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut variables: Vec<(String, String)> = base
        .into_iter()
        .filter(|(name, _)| {
            !over
                .iter()
                .any(|(cached, _)| is_same_variable(cached, name))
        })
        .collect();
    variables.extend(over);
    variables
}

/// `variables` with the folders CLIs are usually installed in for the user after the ones
/// already on its `PATH` (the system's when it has none): what is found there today stays first.
fn with_usual_bin_folders(variables: Vec<(String, String)>) -> Vec<(String, String)> {
    let system_path = if cfg!(windows) {
        ""
    } else {
        "/usr/local/bin:/usr/bin:/bin"
    };
    let path = variable_value(&variables, "PATH").unwrap_or(system_path);
    let mut folders: Vec<PathBuf> = std::env::split_paths(path)
        .filter(|folder| !folder.as_os_str().is_empty())
        .collect();
    for folder in usual_bin_folders(&variables) {
        if !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    let joined = std::env::join_paths(folders)
        .ok()
        .and_then(|path| path.into_string().ok());
    match joined {
        Some(path) => overlaid(variables, vec![("PATH".to_owned(), path)]),
        None => variables,
    }
}

/// Exact names worth caching: search paths, the user's home and shell, toolchain roots.
const CACHEABLE_NAMES: &[&str] = &[
    "PATH",
    "HOME",
    "SHELL",
    "LANG",
    "NVM_DIR",
    "NODE_PATH",
    "PYENV_ROOT",
    "CARGO_HOME",
    "RUSTUP_HOME",
    "GOPATH",
    "JAVA_HOME",
];

/// Words that mark a variable as possibly secret: never cached, whatever else it matches.
const SECRET_MARKERS: &[&str] = &["TOKEN", "KEY", "SECRET", "PASSWORD", "AUTH", "CREDENTIAL"];

/// Whether a login-shell variable may be written to the on-disk cache: the allow-listed names,
/// `LC_*` and `XDG_*`, and any `*_HOME` / `*_ROOT` / `*_DIR` holding a path; never a name that
/// mentions a token, key, secret, password, auth or credential.
pub fn is_cacheable(name: &str, value: &str) -> bool {
    if SECRET_MARKERS.iter().any(|marker| name.contains(marker)) {
        return false;
    }
    if CACHEABLE_NAMES.contains(&name) || name.starts_with("LC_") || name.starts_with("XDG_") {
        return true;
    }
    let path_like =
        value.starts_with('/') || value.starts_with('~') || Path::new(value).is_absolute();
    path_like
        && ["_HOME", "_ROOT", "_DIR"]
            .iter()
            .any(|suffix| name.ends_with(suffix))
}

fn read_cache(path: &Path) -> Option<Vec<(String, String)>> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str::<Vec<(String, String)>>(&text)
        .inspect_err(
            |error| tracing::warn!(%error, "the cached login shell environment is unreadable"),
        )
        .ok()
        .map(|variables| {
            // A version that let the AppImage's environment through saved its mount too.
            without_mounted_app_images(variables)
                .into_iter()
                .filter(|(name, value)| is_cacheable(name, value))
                .collect::<Vec<_>>()
        })
        .filter(|variables| !variables.is_empty())
}

/// Written whole to a private temporary file, then renamed over the cache.
fn write_cache(path: &Path, variables: &[(String, String)]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        create_private_dir(parent)?;
    }
    let temporary = path.with_extension("json.tmp");
    let mut options = OpenOptions::new();
    options.create(true).write(true).truncate(true);
    // Private to the user (on Windows, the data folder's access list is the user's).
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&temporary)?;
    file.write_all(&serde_json::to_vec(variables).map_err(std::io::Error::other)?)?;
    file.sync_all()?;
    fs::rename(&temporary, path)
}
