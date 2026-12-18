/// The most open files macOS lets a process ask for without knowing the system's own limit
/// (`OPEN_MAX`).
#[cfg(target_os = "macos")]
const MACOS_OPEN_MAX: u64 = 10_240;

/// Raises this process's limit of open files (its soft `RLIMIT_NOFILE`) on macOS, where an app
/// opened from Finder or the Dock gets 256: FSEvents, through `notify`, takes a twelfth of it for
/// the paths all the app's watchers follow (21), and the sessions' tools inherit it. Up to the
/// hard limit, at most `OPEN_MAX` (10,240). Never lowered; nothing done elsewhere (Linux sessions
/// get the desktop's limit, and inotify takes no file per folder).
///
/// Returns the soft limit in effect afterwards (`None`: unlimited, or not macOS).
pub fn raise_open_files_limit() -> Option<u64> {
    #[cfg(target_os = "macos")]
    {
        use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};

        let limit = getrlimit(Resource::Nofile);
        let wanted = limit
            .maximum
            .map_or(MACOS_OPEN_MAX, |hard| hard.min(MACOS_OPEN_MAX));
        let current = limit.current?;
        if current >= wanted {
            return Some(current);
        }
        let raised = Rlimit {
            current: Some(wanted),
            maximum: limit.maximum,
        };
        match setrlimit(Resource::Nofile, raised) {
            Ok(()) => Some(wanted),
            Err(error) => {
                tracing::warn!(%error, current, wanted, "the open files limit was not raised");
                Some(current)
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}
