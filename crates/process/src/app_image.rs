//! What an AppImage's launcher adds to the environment of the app, and must not reach the
//! programs the app starts.
//!
//! The AppImage's `AppRun` and its GTK hook point the app at the libraries and data mounted at
//! `$APPDIR` (`/tmp/.mount_<name>`). A program of the user's started with them loads the
//! AppImage's libraries instead of the system's: `python3` does not start, `git fetch` fails in
//! `libcurl`. The app's own process keeps them: WebKit's helper processes need the libraries, and
//! the updater and the relaunch read `$APPIMAGE`.
//!
//! The launcher puts its folders before the user's in each list and keeps nothing of what it
//! overwrites, so the user's entries are what is left of a list without the AppImage's, and a
//! variable that only named the AppImage is unset.

use std::env;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// The AppImage's folder, set by its runtime (or by the GTK hook, when it was extracted).
const APPDIR: &str = "APPDIR";

/// What the runtime says about the AppImage and how it was started.
const LAUNCHER_NAMES: [&str; 4] = [APPDIR, "APPIMAGE", "ARGV0", "OWD"];

/// Values `AppRun` and the GTK hook set whatever the user had, which name no folder.
const LAUNCHER_VALUES: [(&str, &str); 3] = [
    ("PYTHONDONTWRITEBYTECODE", "1"),
    ("GTK_THEME", "Adwaita:dark"),
    ("GTK_THEME", "Adwaita:light"),
];

/// How the runtime names the folder it mounts an AppImage at.
const MOUNT_PREFIX: &[u8] = b".mount_";

/// `variables` without what the AppImage in their `APPDIR` added; as they are without one (and
/// off Linux, where there are no AppImages).
pub fn without_app_image(variables: Vec<(String, String)>) -> Vec<(String, String)> {
    let Some(app_dir) = app_dir_in(variables.iter().map(|(name, value)| (name, value))) else {
        return variables;
    };
    variables
        .into_iter()
        .filter_map(|(name, value)| {
            let trace = trace_in(OsStr::new(&name), OsStr::new(&value), &app_dir);
            changed(name, value, trace)
        })
        .collect()
}

/// `variables`, saved by an app that ran as an AppImage, without the folders of its mount: gone
/// by now, or another version's.
pub fn without_mounted_app_images(variables: Vec<(String, String)>) -> Vec<(String, String)> {
    variables
        .into_iter()
        .filter_map(|(name, value)| {
            let trace = trace_in_folders(OsStr::new(&name), OsStr::new(&value), is_mounted);
            changed(name, value, trace)
        })
        .collect()
}

/// `command`, which inherits this process's environment, gets none of what the AppImage this
/// process runs from added to it, and does not start in the AppImage's folder, where `AppRun`
/// starts the app. Before any other change of its environment or folder.
pub fn leave_app_image_out(command: &mut Command) {
    static OF_THIS_PROCESS: OnceLock<Inherited> = OnceLock::new();
    let inherited = OF_THIS_PROCESS.get_or_init(Inherited::of_this_process);
    for (name, trace) in &inherited.traces {
        match trace {
            Trace::Whole => command.env_remove(name),
            Trace::Beside(users) => command.env(name, users),
        };
    }
    if let Some(folder) = &inherited.folder {
        command.current_dir(folder);
    }
}

/// What a child of this process must not inherit from the AppImage.
#[derive(Default)]
struct Inherited {
    traces: Vec<(OsString, Trace)>,
    /// Where it starts instead of in the AppImage's folder.
    folder: Option<PathBuf>,
}

impl Inherited {
    fn of_this_process() -> Self {
        let variables: Vec<(OsString, OsString)> = env::vars_os().collect();
        let Some(app_dir) = app_dir_in(variables.iter().map(|(name, value)| (name, value))) else {
            return Self::default();
        };
        let is_in_app_image = env::current_dir().is_ok_and(|folder| folder.starts_with(&app_dir));
        Self {
            folder: is_in_app_image.then(folder_of_the_launch),
            traces: variables
                .into_iter()
                .filter_map(|(name, value)| {
                    let trace = trace_in(&name, &value, &app_dir)?;
                    Some((name, trace))
                })
                .collect(),
        }
    }
}

/// Where the user started the AppImage (`$OWD`), else their home, else `/`.
fn folder_of_the_launch() -> PathBuf {
    ["OWD", "HOME"]
        .into_iter()
        .filter_map(env::var_os)
        .map(PathBuf::from)
        .find(|folder| folder.is_absolute() && folder.is_dir())
        .unwrap_or_else(|| PathBuf::from("/"))
}

/// What the AppImage left in a variable.
enum Trace {
    /// All of it: the variable goes.
    Whole,
    /// Entries beside the user's, which are these.
    Beside(OsString),
}

/// The variable once `trace` is out of it.
fn changed(name: String, value: String, trace: Option<Trace>) -> Option<(String, String)> {
    match trace {
        None => Some((name, value)),
        Some(Trace::Whole) => None,
        // Part of a UTF-8 value is UTF-8.
        Some(Trace::Beside(users)) => Some((name, users.into_string().ok()?)),
    }
}

/// The AppImage's folder: an absolute `APPDIR` other than `/`, which everything is under.
fn app_dir_in<S: AsRef<OsStr>>(mut variables: impl Iterator<Item = (S, S)>) -> Option<PathBuf> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    variables
        .find(|(name, _)| name.as_ref() == APPDIR)
        .map(|(_, folder)| PathBuf::from(folder.as_ref()))
        .filter(|folder| folder.is_absolute() && folder.parent().is_some())
}

/// What the AppImage at `app_dir` left in the variable `name`; `None` when nothing. The mounts
/// of other AppImages count: the app was started from a program of theirs, or relaunched by a
/// version that passed its own environment on.
fn trace_in(name: &OsStr, value: &OsStr, app_dir: &Path) -> Option<Trace> {
    let is_the_launchers = LAUNCHER_NAMES.iter().any(|launcher| name == *launcher)
        || LAUNCHER_VALUES
            .iter()
            .any(|(launcher, set)| name == *launcher && value == *set);
    if is_the_launchers {
        return Some(Trace::Whole);
    }
    trace_in_folders(name, value, |folder| {
        folder.starts_with(app_dir) || is_mounted(folder)
    })
}

/// What is left in the list of folders `value` by an AppImage whose folders `is_app_image`
/// tells.
fn trace_in_folders(
    name: &OsStr,
    value: &OsStr,
    is_app_image: impl Fn(&Path) -> bool,
) -> Option<Trace> {
    let mut folders: Vec<PathBuf> = env::split_paths(value).collect();
    let first = folders.iter().position(|folder| is_app_image(folder))?;
    // `<its folders>:<the user's list>` with no list: the empty entry it ends with would mean
    // the current folder.
    if let [.., before, last] = folders.as_slice()
        && last.as_os_str().is_empty()
        && is_app_image(before)
    {
        folders.pop();
    }
    folders.retain(|folder| !is_app_image(folder));
    // The GTK hook adds the system's data folder after its own, before the user's list.
    if name == "XDG_DATA_DIRS"
        && let Some((added, users)) = folders.get(first..).and_then(<[PathBuf]>::split_first)
        && added == Path::new("/usr/share")
        && users.contains(added)
    {
        folders.remove(first);
    }
    if folders.is_empty() {
        return Some(Trace::Whole);
    }
    // They come from a list, so they can be joined into one.
    env::join_paths(folders).ok().map(Trace::Beside)
}

/// Whether `folder` is in a folder an AppImage is mounted at.
fn is_mounted(folder: &Path) -> bool {
    folder.is_absolute()
        && folder.components().any(|component| {
            component
                .as_os_str()
                .as_encoded_bytes()
                .starts_with(MOUNT_PREFIX)
        })
}
