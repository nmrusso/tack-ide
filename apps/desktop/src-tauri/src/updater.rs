//! In-app updates (TECHNICAL.md §6.1, App updates): the AppImage, the macOS `.app` and the app the
//! Windows installer installed, signed releases, checked on startup, installed only after the user
//! confirms, applied on the next start (open sessions come back through the normal restore flow).
//!
//! The updater is off unless **both** hold:
//! - the build carries the updater's public key and endpoint (`TACK_UPDATER_PUBKEY`,
//!   `TACK_UPDATER_ENDPOINT`, read at compile time; CI sets them, a local build does not);
//! - the app runs as an AppImage (`APPIMAGE` set by the AppImage runtime), from a macOS `.app`
//!   bundle, which the update replaces, or as installed by the Windows (NSIS) installer, which
//!   the next release's installer updates (`Installation`). A `.deb` updates through its package,
//!   never in-app.
//!
//! On Windows the plugin's install runs the new installer and ends the process at once, without
//! the app's shutdown. So there the verified download is kept (`UpdateInstaller`) and run once the
//! app has shut down and closed its log (`AppExit::install_after_run`): the installer then runs in
//! its passive mode and, when the user asked to restart, starts the new version.
//!
//! When it is on, `tauri-plugin-updater` is registered (configured here, not in
//! `tauri.conf.json`); when it is off it is not, and `check_for_update` answers "no update"
//! without touching the network. "Restart to update" is `restart_app` (`relaunch`).

use std::ffi::OsStr;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use tauri::utils::config::BundleType;
use tauri::{AppHandle, Url};
use tauri_plugin_updater::{Update, Updater, UpdaterBuilder, UpdaterExt};
use tauri_specta::Event;

/// The updater settings this build carries: the minisign public key the releases are signed
/// with and the `https` endpoint of `latest.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdaterSettings {
    pubkey: String,
    endpoint: Url,
}

impl UpdaterSettings {
    /// What the build was compiled with (`TACK_UPDATER_PUBKEY`, `TACK_UPDATER_ENDPOINT`).
    pub fn of_build() -> Option<Self> {
        Self::from_parts(
            option_env!("TACK_UPDATER_PUBKEY"),
            option_env!("TACK_UPDATER_ENDPOINT"),
        )
    }

    /// Both a public key and an `https` endpoint, or none: a blank or missing value (CI without
    /// the secret) or an endpoint that is not an `https` URL turns the updater off.
    pub fn from_parts(pubkey: Option<&str>, endpoint: Option<&str>) -> Option<Self> {
        let pubkey = pubkey.map(str::trim).filter(|key| !key.is_empty())?;
        let endpoint = endpoint.map(str::trim).filter(|url| !url.is_empty())?;
        let endpoint = Url::parse(endpoint)
            .inspect_err(|error| tracing::warn!(%error, "updater endpoint is not a URL"))
            .ok()
            .filter(|url| url.scheme() == "https")?;
        Some(Self {
            pubkey: pubkey.to_owned(),
            endpoint,
        })
    }

    /// The settings that apply to this run: the build's, only when the app runs from an
    /// installation the updater can replace.
    pub fn for_this_run(build: Option<Self>, installation: Installation) -> Option<Self> {
        build.filter(|_| installation.updates_in_app())
    }

    /// The build's settings for this process.
    pub fn of_this_run() -> Option<Self> {
        Self::for_this_run(Self::of_build(), Installation::of_this_process())
    }

    pub fn pubkey(&self) -> &str {
        &self.pubkey
    }

    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    /// Writes `plugins.updater` (public key and endpoint) into the app's configuration, where
    /// `tauri-plugin-updater` reads it when it is registered. Only a signature that names the
    /// version announced is accepted: an older release cannot be offered as a newer one.
    pub fn configure(&self, config: &mut tauri::Config) {
        config.plugins.0.insert(
            "updater".to_owned(),
            serde_json::json!({
                "pubkey": self.pubkey,
                "endpoints": [self.endpoint.as_str()],
                "requireSignedVersion": true,
            }),
        );
    }
}

/// What the running app was installed as, which decides whether it updates itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Installation {
    /// An AppImage: the update replaces the `.AppImage` file.
    AppImage,
    /// A macOS application bundle (`<name>.app/Contents/MacOS/<executable>`): the update
    /// replaces the `.app` folder.
    MacApp,
    /// The app as the Windows (NSIS) installer installed it: the update is the next release's
    /// installer, run over it.
    WindowsInstaller,
    /// Anything else (a `.deb`, a development build): updated by other means.
    Unmanaged,
}

impl Installation {
    /// From `appimage`, the value of `APPIMAGE` (the path of the running AppImage, set by its
    /// runtime), and `executable`, the running program's path.
    pub fn of(appimage: Option<&OsStr>, executable: Option<&Path>) -> Self {
        if appimage.is_some_and(|path| !path.is_empty()) {
            return Self::AppImage;
        }
        if executable.is_some_and(is_in_mac_app_bundle) {
            return Self::MacApp;
        }
        Self::Unmanaged
    }

    /// On Windows, from the bundle the running executable came in (`bundle`: what the bundler
    /// wrote into it, `tauri::utils::platform::bundle_type`): only the NSIS installer's updates
    /// in-app; a development build has none.
    pub fn of_windows_bundle(bundle: Option<BundleType>) -> Self {
        if bundle == Some(BundleType::Nsis) {
            Self::WindowsInstaller
        } else {
            Self::Unmanaged
        }
    }

    /// This process's: `APPIMAGE` from its environment, and its executable on macOS only; on
    /// Windows, its bundle.
    pub fn of_this_process() -> Self {
        if cfg!(windows) {
            return Self::of_windows_bundle(tauri::utils::platform::bundle_type());
        }
        let executable = if cfg!(target_os = "macos") {
            std::env::current_exe().ok()
        } else {
            None
        };
        Self::of(
            std::env::var_os("APPIMAGE").as_deref(),
            executable.as_deref(),
        )
    }

    /// Whether the in-app updater can replace this installation.
    pub fn updates_in_app(self) -> bool {
        matches!(self, Self::AppImage | Self::MacApp | Self::WindowsInstaller)
    }
}

/// `<anything>.app/Contents/MacOS/<executable>`.
fn is_in_mac_app_bundle(executable: &Path) -> bool {
    let Some(macos) = executable.parent() else {
        return false;
    };
    let Some(contents) = macos.parent() else {
        return false;
    };
    macos.file_name() == Some(OsStr::new("MacOS"))
        && contents.file_name() == Some(OsStr::new("Contents"))
        && contents
            .parent()
            .and_then(Path::extension)
            .is_some_and(|extension| extension == "app")
}

/// A newer signed release, for the UI: the `update-available` event on startup and what
/// `check_for_update` returns. `date` is RFC 3339 when the release says it.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type, tauri_specta::Event,
)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "update-available")]
pub struct UpdateAvailable {
    pub version: String,
    pub current_version: String,
    pub notes: Option<String>,
    pub date: Option<String>,
}

impl From<&Update> for UpdateAvailable {
    fn from(update: &Update) -> Self {
        Self {
            version: update.version.clone(),
            current_version: update.current_version.clone(),
            notes: update.body.clone().filter(|notes| !notes.trim().is_empty()),
            date: update
                .raw_json
                .get("pub_date")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
        }
    }
}

/// How far the download of an update is, sent on `install_update`'s channel: bytes so far and
/// the total when the server says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDownloadProgress {
    #[specta(type = specta_typescript::Number)]
    pub downloaded_bytes: u64,
    #[specta(type = Option<specta_typescript::Number>)]
    pub total_bytes: Option<u64>,
}

/// Turns the downloader's chunks into a few progress reports: one per percent when the total
/// is known, one per MiB otherwise, and always the last chunk.
#[derive(Debug, Default)]
pub struct DownloadProgressThrottle {
    downloaded: u64,
    reported: Option<u64>,
}

impl DownloadProgressThrottle {
    /// Bytes between reports when the total is unknown.
    pub const UNKNOWN_TOTAL_STEP: u64 = 1024 * 1024;

    /// Adds a chunk of `chunk` bytes; returns the progress to report, if any.
    pub fn chunk(&mut self, chunk: usize, total: Option<u64>) -> Option<UpdateDownloadProgress> {
        self.downloaded = self
            .downloaded
            .saturating_add(u64::try_from(chunk).unwrap_or(u64::MAX));
        let step = match total {
            Some(total) if total > 0 => (total / 100).max(1),
            _ => Self::UNKNOWN_TOTAL_STEP,
        };
        let finished = total.is_some_and(|total| self.downloaded >= total);
        let due = match self.reported {
            None => true,
            Some(reported) => self.downloaded.saturating_sub(reported) >= step,
        };
        (due || finished).then(|| {
            self.reported = Some(self.downloaded);
            UpdateDownloadProgress {
                downloaded_bytes: self.downloaded,
                total_bytes: total,
            }
        })
    }
}

/// Why an update could not be checked or installed.
#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    /// This build or this run has no updater (no key/endpoint, or not an AppImage).
    #[error("in-app updates are off for this build")]
    Disabled,
    /// `install_update` without a newer release.
    #[error("there is no update to install")]
    NoUpdate,
    /// `install_update` while an install is already under way.
    #[error("an update is already being installed")]
    Busy,
    #[error(transparent)]
    Updater(#[from] tauri_plugin_updater::Error),
}

/// The release the last check found, which `install_update` installs, and whether an install
/// is under way: one at a time, and a check meanwhile does not replace the release being
/// installed.
#[derive(Debug)]
pub struct PendingUpdate<U> {
    state: Mutex<PendingState<U>>,
}

#[derive(Debug)]
struct PendingState<U> {
    found: Option<U>,
    installing: bool,
}

impl<U> Default for PendingUpdate<U> {
    fn default() -> Self {
        Self {
            state: Mutex::new(PendingState {
                found: None,
                installing: false,
            }),
        }
    }
}

impl<U: Clone> PendingUpdate<U> {
    /// A check found `update` (`None`: nothing newer). Ignored while an install runs.
    pub fn checked(&self, update: Option<U>) {
        let mut state = self.lock();
        if !state.installing {
            state.found = update;
        }
    }

    /// The release the last check found.
    pub fn found(&self) -> Option<U> {
        self.lock().found.clone()
    }

    /// Starts an install; `Busy` while another one runs. It ends when the returned guard is
    /// dropped.
    pub fn begin_install(&self) -> Result<InstallInFlight<'_, U>, UpdateError> {
        let mut state = self.lock();
        if state.installing {
            return Err(UpdateError::Busy);
        }
        state.installing = true;
        Ok(InstallInFlight { pending: self })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, PendingState<U>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// An install under way (`PendingUpdate::begin_install`); dropping it ends it.
#[derive(Debug)]
pub struct InstallInFlight<'a, U: Clone> {
    pending: &'a PendingUpdate<U>,
}

impl<U: Clone> InstallInFlight<'_, U> {
    /// The release to install: the one the last check found.
    pub fn update(&self) -> Option<U> {
        self.pending.found()
    }

    /// The install checked again itself and found `update`.
    pub fn remember(&self, update: Option<U>) {
        self.pending.lock().found = update;
    }

    /// The release was installed: nothing is pending any more.
    pub fn installed(self) {
        self.pending.lock().found = None;
    }
}

impl<U: Clone> Drop for InstallInFlight<'_, U> {
    fn drop(&mut self) {
        self.pending.lock().installing = false;
    }
}

/// An update downloaded and verified, to run once the app has shut down (Windows): the release's
/// installer, which replaces the installed app, then starts it again when asked.
pub struct UpdateInstaller {
    update: Update,
    bytes: Vec<u8>,
    restart: bool,
}

impl UpdateInstaller {
    /// The version it installs.
    pub fn version(&self) -> &str {
        &self.update.version
    }

    /// The installer starts the new version once it is done (the user asked to restart).
    #[must_use]
    pub fn restarting(mut self, restart: bool) -> Self {
        self.restart = restart;
        self
    }

    pub fn restarts(&self) -> bool {
        self.restart
    }

    /// Checks the signature again and runs the installer (passive, `/UPDATE`, and `/R` when it
    /// restarts the app). On Windows the process ends here once the installer started.
    pub fn run(self) -> Result<(), tauri_plugin_updater::Error> {
        self.update
            .restart_after_install(self.restart)
            .install(&self.bytes)
    }
}

impl std::fmt::Debug for UpdateInstaller {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UpdateInstaller")
            .field("version", &self.update.version)
            .field("bytes", &self.bytes.len())
            .field("restart", &self.restart)
            .finish()
    }
}

/// Tauri managed state: the updater of this run (absent when updates are off), the release
/// the last check found, which `install_update` installs, and on Windows the installer it
/// downloaded, which runs on exit.
pub struct AppUpdates {
    updater: Option<Updater>,
    pending: PendingUpdate<Update>,
    on_exit: Mutex<Option<UpdateInstaller>>,
}

impl AppUpdates {
    /// Updates off: every check answers "no update".
    pub fn disabled() -> Self {
        Self {
            updater: None,
            pending: PendingUpdate::default(),
            on_exit: Mutex::new(None),
        }
    }

    /// From the registered updater plugin (`register_plugins` ran with the same settings).
    pub fn of_app(app: &AppHandle, settings: Option<&UpdaterSettings>) -> Self {
        let Some(settings) = settings else {
            return Self::disabled();
        };
        match app
            .updater_builder()
            .pubkey(settings.pubkey())
            .endpoints(vec![settings.endpoint().clone()])
            .and_then(UpdaterBuilder::build)
        {
            Ok(updater) => Self {
                updater: Some(updater),
                pending: PendingUpdate::default(),
                on_exit: Mutex::new(None),
            },
            Err(error) => {
                tracing::warn!(%error, "updater not built: in-app updates are off");
                Self::disabled()
            }
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.updater.is_some()
    }

    /// Asks the endpoint for a newer signed release; remembers it for `install` (unless an
    /// install runs: it keeps the release it installs). `None` when there is none, or when
    /// updates are off.
    pub async fn check(&self) -> Result<Option<UpdateAvailable>, UpdateError> {
        let Some(updater) = &self.updater else {
            return Ok(None);
        };
        let update = updater.check().await?;
        let available = update.as_ref().map(UpdateAvailable::from);
        self.pending.checked(update);
        Ok(available)
    }

    /// Downloads the release found by the last check (checking again if there was none),
    /// verifies its signature and replaces the AppImage or the `.app`, or on Windows keeps the
    /// installer to run on exit (`take_installer`); the new version runs on the next start.
    /// Reports the download on `on_progress`. One at a time: `Busy` while another runs.
    pub async fn install(
        &self,
        mut on_progress: impl FnMut(UpdateDownloadProgress),
    ) -> Result<(), UpdateError> {
        let Some(updater) = &self.updater else {
            return Err(UpdateError::Disabled);
        };
        let installing = self.pending.begin_install()?;
        let update = match installing.update() {
            Some(update) => update,
            None => {
                let found = updater.check().await?;
                installing.remember(found.clone());
                found.ok_or(UpdateError::NoUpdate)?
            }
        };
        let mut throttle = DownloadProgressThrottle::default();
        let bytes = update
            .download(
                |chunk, total| {
                    if let Some(progress) = throttle.chunk(chunk, total) {
                        on_progress(progress);
                    }
                },
                || {},
            )
            .await?;
        if cfg!(windows) {
            // The plugin's install would run the installer and end the process now. The download
            // was verified; the installer is verified again before it runs.
            tracing::info!(version = %update.version, "update downloaded: its installer runs on exit");
            *self.on_exit.lock().unwrap_or_else(PoisonError::into_inner) = Some(UpdateInstaller {
                update,
                bytes,
                restart: false,
            });
        } else {
            update.install(bytes)?;
            tracing::info!(version = %update.version, "update installed: applies on the next start");
        }
        installing.installed();
        Ok(())
    }

    /// The installer `install` downloaded on Windows, to run once the app has shut down. Taken
    /// once.
    pub fn take_installer(&self) -> Option<UpdateInstaller> {
        self.on_exit
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }
}

/// Registers the updater plugin when `settings` is on (after writing the updater's
/// configuration into `context`).
pub fn register_plugins(
    builder: tauri::Builder<tauri::Wry>,
    context: &mut tauri::Context<tauri::Wry>,
    settings: Option<&UpdaterSettings>,
) -> tauri::Builder<tauri::Wry> {
    let Some(settings) = settings else {
        tracing::info!(
            "in-app updates are off (no updater key/endpoint, or not an AppImage, a macOS app or \
             the Windows installer's)"
        );
        return builder;
    };
    settings.configure(context.config_mut());
    builder.plugin(
        tauri_plugin_updater::Builder::new()
            .pubkey(settings.pubkey())
            .build(),
    )
}

/// The startup check: in the background, so a slow or absent network never delays the app; a
/// newer release is announced with `update-available`. After `mount_events`.
pub fn check_on_startup(app: &AppHandle) {
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let updates = tauri::Manager::state::<AppUpdates>(&handle);
        if !updates.is_enabled() {
            return;
        }
        match updates.check().await {
            Ok(Some(update)) => {
                tracing::info!(version = %update.version, "update available");
                if let Err(error) = update.emit(&handle) {
                    tracing::warn!(%error, "cannot announce the update");
                }
            }
            Ok(None) => tracing::info!("the app is up to date"),
            Err(error) => tracing::warn!(%error, "update check failed"),
        }
    });
}
