use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use shared::ProcessEnvironment;

/// System-wide git config when `GIT_CONFIG_SYSTEM` does not name another.
const SYSTEM_CONFIG: &str = "/etc/gitconfig";

/// Where git's global configuration and global excludes are, found the way git (and the
/// `ignore` crate) finds them, but from the variables of a `ProcessEnvironment` instead of the
/// process's own: `GIT_CONFIG_GLOBAL`, `~/.gitconfig`, `$XDG_CONFIG_HOME/git/config` (default
/// `~/.config`) and `GIT_CONFIG_SYSTEM` (default `/etc/gitconfig`), the first that sets
/// `core.excludesFile` naming the excludes file, else `$XDG_CONFIG_HOME/git/ignore`.
pub(crate) struct GitGlobalConfig {
    environment: Arc<dyn ProcessEnvironment>,
}

/// The locations one environment gives.
struct Locations {
    home: Option<PathBuf>,
    global: Option<PathBuf>,
    xdg: Option<PathBuf>,
    system: PathBuf,
}

impl GitGlobalConfig {
    pub(crate) fn new(environment: Arc<dyn ProcessEnvironment>) -> Self {
        Self { environment }
    }

    /// The config files that can name the global excludes, most important first (they may not
    /// exist).
    pub(crate) fn config_files(&self) -> Vec<PathBuf> {
        let locations = self.locations();
        let mut files: Vec<PathBuf> = locations.global.into_iter().collect();
        files.extend(locations.home.map(|home| home.join(".gitconfig")));
        files.extend(locations.xdg.map(|xdg| xdg.join("git/config")));
        files.push(locations.system);
        files
    }

    /// The global excludes file (it may not exist); `None` when the environment gives no home
    /// and no config names one.
    pub(crate) fn excludes_file(&self) -> Option<PathBuf> {
        let locations = self.locations();
        let named_in = |config: PathBuf| {
            fs::read(config)
                .ok()
                .and_then(|text| excludes_file_in(&text, locations.home.as_deref()))
        };
        locations
            .global
            .clone()
            .and_then(named_in)
            .or_else(|| {
                locations
                    .home
                    .as_ref()
                    .and_then(|home| named_in(home.join(".gitconfig")))
            })
            .or_else(|| {
                locations
                    .xdg
                    .as_ref()
                    .and_then(|xdg| named_in(xdg.join("git/config")))
            })
            .or_else(|| named_in(locations.system.clone()))
            .or_else(|| locations.xdg.as_ref().map(|xdg| xdg.join("git/ignore")))
    }

    fn locations(&self) -> Locations {
        let variables = self.environment.variables();
        let variable = |name: &str| {
            variables
                .iter()
                .rev()
                .find(|(key, _)| shared::is_same_variable(key, name))
                .map(|(_, value)| PathBuf::from(value))
                .filter(|path| !path.as_os_str().is_empty())
        };
        // Git for Windows takes `USERPROFILE` when `HOME` is not set.
        let home = variable("HOME").or_else(|| {
            if cfg!(windows) {
                variable("USERPROFILE")
            } else {
                None
            }
        });
        let xdg = variable("XDG_CONFIG_HOME").or_else(|| home.as_ref().map(|h| h.join(".config")));
        Locations {
            global: variable("GIT_CONFIG_GLOBAL"),
            system: variable("GIT_CONFIG_SYSTEM").unwrap_or_else(|| PathBuf::from(SYSTEM_CONFIG)),
            home,
            xdg,
        }
    }
}

/// The `excludesFile` a git config sets (any section, any case, the first one), with a leading
/// `~` expanded to `home`. Like the `ignore` crate, not a full INI reading: a line
/// `excludesfile = <one word, maybe quoted>`.
fn excludes_file_in(config: &[u8], home: Option<&Path>) -> Option<PathBuf> {
    String::from_utf8_lossy(config).lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        if !key.trim().eq_ignore_ascii_case("excludesfile") {
            return None;
        }
        let value = value.trim();
        let value = value.strip_prefix('"').unwrap_or(value);
        let value = value.strip_suffix('"').unwrap_or(value).trim();
        if value.is_empty() || value.contains(char::is_whitespace) {
            return None;
        }
        Some(expand_tilde(value, home))
    })
}

/// `~` or `~/…` at the start of `path` is `home`; `~user` is kept as written.
fn expand_tilde(path: &str, home: Option<&Path>) -> PathBuf {
    match (path.strip_prefix('~'), home) {
        (Some(""), Some(home)) => home.to_path_buf(),
        (Some(rest), Some(home)) if rest.starts_with('/') => {
            home.join(rest.trim_start_matches('/'))
        }
        _ => PathBuf::from(path),
    }
}
