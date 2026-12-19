use std::fs;
use std::path::{Path, PathBuf};

use shared::variable_value;

/// How many nvm aliases are followed from `default` to a version (`lts/*` → `lts/jod` → `v22…`).
const MAX_NVM_ALIASES: usize = 5;

/// Where a tool keeps its programs: under the folder `variable` holds, else under `in_base` of
/// the folder `base` (a variable: the user's home, or a Windows known folder) holds.
struct BinFolder {
    variable: Option<&'static str>,
    base: &'static str,
    in_base: &'static str,
    bin: &'static str,
}

#[cfg(unix)]
const fn bin_folder(
    variable: Option<&'static str>,
    in_home: &'static str,
    bin: &'static str,
) -> BinFolder {
    BinFolder {
        variable,
        base: "HOME",
        in_base: in_home,
        bin,
    }
}

/// The user's own folders, the package managers' and the version managers' that keep a link to
/// the current version (nvm does not: see [`nvm_default_bin`]).
#[cfg(unix)]
const BIN_FOLDERS: &[BinFolder] = &[
    bin_folder(None, ".local", "bin"),
    bin_folder(None, "", "bin"),
    bin_folder(Some("PNPM_HOME"), ".local/share/pnpm", ""),
    bin_folder(Some("PNPM_HOME"), ".local/share/pnpm", "bin"),
    bin_folder(None, ".npm-global", "bin"),
    bin_folder(Some("BUN_INSTALL"), ".bun", "bin"),
    bin_folder(Some("CARGO_HOME"), ".cargo", "bin"),
    bin_folder(Some("DENO_INSTALL"), ".deno", "bin"),
    bin_folder(Some("VOLTA_HOME"), ".volta", "bin"),
    bin_folder(Some("MISE_DATA_DIR"), ".local/share/mise", "shims"),
    bin_folder(Some("ASDF_DATA_DIR"), ".asdf", "shims"),
    bin_folder(Some("FNM_DIR"), ".local/share/fnm", "aliases/default/bin"),
    bin_folder(Some("N_PREFIX"), "n", "bin"),
];

/// A folder under the Windows known folder `base` holds (`USERPROFILE`, `APPDATA`,
/// `LOCALAPPDATA`, `ProgramFiles`).
#[cfg(windows)]
const fn windows_folder(
    variable: Option<&'static str>,
    base: &'static str,
    in_base: &'static str,
    bin: &'static str,
) -> BinFolder {
    BinFolder {
        variable,
        base,
        in_base,
        bin,
    }
}

/// On Windows: Claude Code's own installer (`%USERPROFILE%\.local\bin\claude.exe`), npm's
/// global folder (`%APPDATA%\npm`, where `claude.cmd` and `codex.cmd` go), the other package
/// and version managers', winget's links, Git, the GitHub CLI and Node.js for one user or for
/// all (`%ProgramFiles%`, where nvm-windows links the current Node.js by default).
#[cfg(windows)]
const BIN_FOLDERS: &[BinFolder] = &[
    windows_folder(None, "USERPROFILE", ".local", "bin"),
    windows_folder(None, "APPDATA", "npm", ""),
    windows_folder(Some("PNPM_HOME"), "LOCALAPPDATA", "pnpm", ""),
    windows_folder(Some("BUN_INSTALL"), "USERPROFILE", ".bun", "bin"),
    windows_folder(Some("CARGO_HOME"), "USERPROFILE", ".cargo", "bin"),
    windows_folder(Some("DENO_INSTALL"), "USERPROFILE", ".deno", "bin"),
    windows_folder(Some("VOLTA_HOME"), "LOCALAPPDATA", "Volta", "bin"),
    windows_folder(Some("SCOOP"), "USERPROFILE", "scoop", "shims"),
    windows_folder(Some("MISE_DATA_DIR"), "LOCALAPPDATA", "mise", "shims"),
    windows_folder(None, "LOCALAPPDATA", r"Microsoft\WinGet", "Links"),
    windows_folder(None, "LOCALAPPDATA", r"Programs\Git", "cmd"),
    windows_folder(None, "ProgramFiles", "Git", "cmd"),
    windows_folder(None, "ProgramFiles", "GitHub CLI", ""),
    windows_folder(Some("NVM_SYMLINK"), "ProgramFiles", "nodejs", ""),
];

/// Where a package manager of the system keeps its programs, outside any home, when the system
/// does not put it on the `PATH` of an app opened from the desktop: Homebrew (`/opt/homebrew` on
/// Apple silicon, `/usr/local` on Intel), whose `shellenv` the user's `.zprofile` runs. An app
/// opened from Finder or the Dock gets `/usr/bin:/bin:/usr/sbin:/sbin` only.
#[cfg(target_os = "macos")]
const SYSTEM_BIN_FOLDERS: &[&str] = &["/opt/homebrew/bin", "/opt/homebrew/sbin", "/usr/local/bin"];
/// On Linux, the system's package managers install in folders every `PATH` has; on Windows they
/// are under known folders ([`BIN_FOLDERS`]).
#[cfg(not(target_os = "macos"))]
const SYSTEM_BIN_FOLDERS: &[&str] = &[];

/// The folders programs are usually installed in for one user, that exist, for a user whose
/// environment is `environment` (its `HOME`, or Windows' known folders, and the variables that
/// move a tool elsewhere): what their shell's start-up files (on Windows, installers) usually
/// add to `PATH`. The user's own first, then the system's package managers' that an app opened
/// from the desktop lacks (Homebrew on macOS, none on Linux), with or without a `HOME`.
pub fn usual_bin_folders(environment: &[(String, String)]) -> Vec<PathBuf> {
    let mut folders = users_bin_folders(environment);
    folders.extend(
        SYSTEM_BIN_FOLDERS
            .iter()
            .map(PathBuf::from)
            .filter(|folder| folder.is_dir()),
    );
    folders
}

/// The user's own folders of [`usual_bin_folders`]; on Unix, none without a `HOME`.
fn users_bin_folders(environment: &[(String, String)]) -> Vec<PathBuf> {
    let folder_in = |name: &str| {
        variable_value(environment, name)
            .map(PathBuf::from)
            .filter(|folder| folder.is_absolute())
    };
    if cfg!(unix) && folder_in("HOME").is_none() {
        return Vec::new();
    }
    let folders = BIN_FOLDERS.iter().filter_map(|folder| {
        folder
            .variable
            .and_then(folder_in)
            .or_else(|| folder_in(folder.base).map(|base| base.join(folder.in_base)))
            .map(|base| base.join(folder.bin))
    });
    let nvm = folder_in("NVM_DIR").or_else(|| folder_in("HOME").map(|home| home.join(".nvm")));
    folders
        .filter(|folder| folder.is_dir())
        .chain(nvm.as_deref().and_then(nvm_default_bin))
        .collect()
}

/// The programs of nvm's default version (`alias/default`), or of the newest installed when
/// there is no default or it is not installed.
fn nvm_default_bin(nvm: &Path) -> Option<PathBuf> {
    let mut installed: Vec<(Vec<u64>, PathBuf)> = fs::read_dir(nvm.join("versions/node"))
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let version = version_numbers(entry.file_name().to_str()?)?;
            Some((version, entry.path().join("bin")))
        })
        .filter(|(_, bin)| bin.is_dir())
        .collect();
    installed.sort();
    let default = nvm_default_version(nvm).and_then(|wanted| {
        installed
            .iter()
            .rfind(|(version, _)| version.starts_with(&wanted))
    });
    default
        .or_else(|| installed.last())
        .map(|(_, bin)| bin.clone())
}

/// The version `alias/default` leads to, maybe partial (`22`); `None` when it names none.
fn nvm_default_version(nvm: &Path) -> Option<Vec<u64>> {
    let mut alias = "default".to_owned();
    for _ in 0..MAX_NVM_ALIASES {
        let text = fs::read_to_string(nvm.join("alias").join(&alias)).ok()?;
        text.trim().clone_into(&mut alias);
        if let Some(version) = version_numbers(&alias) {
            return Some(version);
        }
    }
    None
}

/// `v22.10.0` or `22` as numbers; `None` when it is not a version.
fn version_numbers(text: &str) -> Option<Vec<u64>> {
    text.strip_prefix('v')
        .unwrap_or(text)
        .split('.')
        .map(|number| number.parse().ok())
        .collect()
}
