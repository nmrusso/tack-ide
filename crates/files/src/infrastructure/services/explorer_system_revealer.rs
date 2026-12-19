use std::ffi::OsString;
use std::os::windows::process::CommandExt as _;
use std::path::{Component, Path, PathBuf, Prefix};
use std::process::{Command, Stdio};

use crate::application::ports::system_revealer::SystemRevealer;
use crate::domain::types::files_error::FilesError;

/// No console window for the program (`CREATE_NO_WINDOW`): a `.bat` stand-in would get one.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// `SystemRevealer` for Windows: `explorer.exe /select,"<path>"` opens the entry's folder in File
/// Explorer with the entry selected (a folder too, inside its parent).
///
/// Explorer reads its own command line, not as the C runtime splits it: a comma ends an option's
/// value and a space ends an argument, unless inside double quotes, and a whole argument in quotes
/// (`"/select,C:\a b"`, what `Command::arg` would write) is not taken as `/select` at all. So the
/// argument goes as it is (`raw_arg`) in the one form Explorer reads, the path alone in quotes; a
/// Windows path cannot hold a `"`. Explorer wants a plain path, not a `\\?\` one. It hands the
/// request to the running Explorer and exits 1 even when it did what was asked, so its exit status
/// says nothing: it is not waited for (where Explorer is not the shell it would stay open).
#[derive(Debug)]
pub(crate) struct ExplorerSystemRevealer {
    /// `explorer.exe` (in the Windows folder; a stand-in in tests).
    explorer: PathBuf,
}

impl ExplorerSystemRevealer {
    /// `explorer.exe` in the Windows folder (`SystemRoot`, else `C:\Windows`), never one found
    /// on the search path.
    pub(crate) fn new() -> Self {
        let windows = std::env::var_os("SystemRoot")
            .filter(|folder| Path::new(folder).is_absolute())
            .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
        Self {
            explorer: windows.join("explorer.exe"),
        }
    }

    /// With `explorer` as the program (tests: a script that records what it is asked).
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn with_program(explorer: PathBuf) -> Self {
        Self { explorer }
    }

    /// Explorer's argument for `path`: `/select,"<path>"`, `path` without a `\\?\` prefix.
    /// `None` for a path Explorer cannot be given (one with a `"`).
    fn select_argument(path: &Path) -> Option<OsString> {
        let path = plain(path);
        if path.as_os_str().as_encoded_bytes().contains(&b'"') {
            return None;
        }
        let mut argument = OsString::from("/select,\"");
        argument.push(path.as_os_str());
        argument.push("\"");
        Some(argument)
    }
}

/// `path` without its `\\?\` prefix (`\\?\C:\a` → `C:\a`, `\\?\UNC\server\share\a` →
/// `\\server\share\a`); any other path as it is.
fn plain(path: &Path) -> PathBuf {
    let mut components = path.components();
    let prefix = match components.next() {
        Some(Component::Prefix(prefix)) => prefix.kind(),
        _ => return path.to_path_buf(),
    };
    let mut plain = match prefix {
        Prefix::VerbatimDisk(drive) => PathBuf::from(format!("{}:", char::from(drive))),
        Prefix::VerbatimUNC(server, share) => {
            let mut root = OsString::from(r"\\");
            root.push(server);
            root.push(r"\");
            root.push(share);
            PathBuf::from(root)
        }
        _ => return path.to_path_buf(),
    };
    for component in components {
        plain.push(component.as_os_str());
    }
    plain
}

impl SystemRevealer for ExplorerSystemRevealer {
    fn reveal(&self, path: &Path) -> Result<(), FilesError> {
        let refused = |reason: String| FilesError::Reveal {
            path: path.display().to_string(),
            reason,
        };
        let argument = Self::select_argument(path)
            .ok_or_else(|| refused("Explorer cannot be given this path".to_owned()))?;
        Command::new(&self.explorer)
            .raw_arg(argument)
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|mut child| {
                // Reaped when it ends, without making the caller wait for it.
                std::thread::spawn(move || child.wait());
            })
            .map_err(|error| refused(error.to_string()))
    }
}
