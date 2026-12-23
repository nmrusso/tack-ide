//! What the tool that started the app left in its environment, and must not reach the
//! programs it starts for the user.
//!
//! In development the app is started by a chain of them (`pnpm dev` → `tauri dev` →
//! `cargo run`), and each one adds variables about its own run. Left there, the user's login
//! shell and every session would get them: nvm refuses to set `node` up while
//! `npm_config_prefix` is set, and a `pnpm` or `cargo` run in a session would take the app's
//! own package for the one it works on.
//!
//! An installed AppImage is started by its `AppRun`, which points it at the libraries it carries:
//! `python3` and `git` of the user's would load them (`process::without_app_image`).
//!
//! Only what those tools set is removed, and only when they left their mark: what the user
//! sets in a start-up file of the shell is read again by the login shell anyway.

use std::path::{Path, PathBuf};

use shared::is_same_variable;

/// Set by every package manager for the scripts it runs.
const PACKAGE_SCRIPT_MARK: &str = "npm_lifecycle_event";
/// Set by `cargo run`.
const CARGO_RUN_MARK: &str = "CARGO_MANIFEST_DIR";

const PACKAGE_SCRIPT_NAMES: [&str; 3] = ["INIT_CWD", "NODE", "PNPM_SCRIPT_SRC_DIR"];
const PACKAGE_SCRIPT_PREFIXES: [&str; 2] = ["npm_", "pnpm_"];

const CARGO_RUN_NAMES: [&str; 8] = [
    "CARGO",
    "CARGO_BIN_NAME",
    "CARGO_MANIFEST_DIR",
    "CARGO_MANIFEST_PATH",
    "CARGO_PRIMARY_PACKAGE",
    "CARGO_TERM_PROGRESS_WHEN",
    "CARGO_TERM_PROGRESS_WIDTH",
    "OUT_DIR",
];
/// `tauri dev` runs the app through `cargo run`. Its other variables (a signing key) are the
/// user's.
const CARGO_RUN_PREFIXES: [&str; 4] = [
    "CARGO_PKG_",
    "TAURI_ANDROID_PACKAGE_NAME_",
    "TAURI_CLI_",
    "TAURI_ENV_",
];

/// `variables` (the app's own) without what the tools that started it added. `app_dir` is the
/// folder of the app's executable: cargo puts its build folders on `LD_LIBRARY_PATH`.
pub fn without_launcher_traces(
    variables: Vec<(String, String)>,
    app_dir: Option<&Path>,
) -> Vec<(String, String)> {
    let variables = process::without_app_image(variables);
    let has = |mark: &str| {
        variables
            .iter()
            .any(|(name, _)| is_same_variable(name, mark))
    };
    let package_script = has(PACKAGE_SCRIPT_MARK);
    let cargo_run = has(CARGO_RUN_MARK);
    variables
        .into_iter()
        .filter(|(name, _)| {
            !(package_script && is_one_of(name, &PACKAGE_SCRIPT_NAMES, &PACKAGE_SCRIPT_PREFIXES)
                || cargo_run && is_one_of(name, &CARGO_RUN_NAMES, &CARGO_RUN_PREFIXES))
        })
        .filter_map(|(name, value)| {
            let is = |variable: &str| is_same_variable(&name, variable);
            let value = if is("PATH") && (package_script || cfg!(windows) && cargo_run) {
                // On Windows `cargo run` puts its build folders on `PATH` (no `LD_LIBRARY_PATH`).
                without_folders(&value, |folder| {
                    package_script && is_package_script_bin(folder)
                        || cfg!(windows) && cargo_run && is_build_folder(folder, app_dir)
                })?
            } else if package_script && is("NODE_PATH") {
                without_folders(&value, is_pnpm_store)?
            } else if cargo_run && is("LD_LIBRARY_PATH") {
                without_folders(&value, |folder| is_build_folder(folder, app_dir))?
            } else if cargo_run && is("GST_PLUGIN_PATH") {
                without_folders(&value, is_tauri_cache)?
            } else {
                value
            };
            Some((name, value))
        })
        .collect()
}

fn is_one_of(name: &str, names: &[&str], prefixes: &[&str]) -> bool {
    names.contains(&name) || prefixes.iter().any(|prefix| name.starts_with(prefix))
}

/// The folders of `value` that `is_trace` does not name, in their order; `None` when none is
/// left.
fn without_folders(value: &str, is_trace: impl Fn(&Path) -> bool) -> Option<String> {
    let kept: Vec<PathBuf> = std::env::split_paths(value)
        .filter(|folder| !is_trace(folder))
        .collect();
    if kept.is_empty() {
        return None;
    }
    std::env::join_paths(kept).ok()?.into_string().ok()
}

fn is_package_script_bin(folder: &Path) -> bool {
    folder.ends_with("node_modules/.bin") || folder.ends_with("node-gyp-bin")
}

fn is_pnpm_store(folder: &Path) -> bool {
    folder
        .components()
        .any(|component| component.as_os_str() == ".pnpm")
}

/// `tauri dev` points GStreamer at the plugins it downloaded.
fn is_tauri_cache(folder: &Path) -> bool {
    folder
        .components()
        .any(|component| component.as_os_str() == "tauri")
}

fn is_build_folder(folder: &Path, app_dir: Option<&Path>) -> bool {
    let of_the_toolchain = folder
        .components()
        .any(|component| component.as_os_str() == "rustlib" || component.as_os_str() == ".rustup");
    of_the_toolchain || app_dir.is_some_and(|app_dir| folder.starts_with(app_dir))
}
