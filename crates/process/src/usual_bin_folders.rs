use std::fs;
use std::path::{Path, PathBuf};

/// How many nvm aliases are followed from `default` to a version (`lts/*` → `lts/jod` → `v22…`).
const MAX_NVM_ALIASES: usize = 5;

/// Where a tool keeps its programs: under the folder `variable` holds, else under `in_home`.
struct BinFolder {
    variable: Option<&'static str>,
    in_home: &'static str,
    bin: &'static str,
}

const fn bin_folder(
    variable: Option<&'static str>,
    in_home: &'static str,
    bin: &'static str,
) -> BinFolder {
    BinFolder {
        variable,
        in_home,
        bin,
    }
}

/// The user's own folders, the package managers' and the version managers' that keep a link to
/// the current version (nvm does not: see [`nvm_default_bin`]).
const BIN_FOLDERS: [BinFolder; 13] = [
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

/// Where a package manager of the system keeps its programs, outside any home, when the system
/// does not put it on the `PATH` of an app opened from the desktop: Homebrew (`/opt/homebrew` on
/// Apple silicon, `/usr/local` on Intel), whose `shellenv` the user's `.zprofile` runs. An app
/// opened from Finder or the Dock gets `/usr/bin:/bin:/usr/sbin:/sbin` only.
#[cfg(target_os = "macos")]
const SYSTEM_BIN_FOLDERS: &[&str] = &["/opt/homebrew/bin", "/opt/homebrew/sbin", "/usr/local/bin"];
/// On Linux, the system's package managers install in folders every `PATH` has.
#[cfg(not(target_os = "macos"))]
const SYSTEM_BIN_FOLDERS: &[&str] = &[];

/// The folders programs are usually installed in for one user, that exist, for a user whose
/// environment is `environment` (its `HOME`, and the variables that move a tool elsewhere):
/// what their shell's start-up files usually add to `PATH`. The user's own first, then the
/// system's package managers' that an app opened from the desktop lacks (Homebrew on macOS,
/// none on Linux), with or without a `HOME`.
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

/// The user's own folders of [`usual_bin_folders`]; empty without a `HOME`.
fn users_bin_folders(environment: &[(String, String)]) -> Vec<PathBuf> {
    let folder_in = |name: &str| {
        environment
            .iter()
            .rev()
            .find(|(key, _)| key == name)
            .map(|(_, value)| PathBuf::from(value))
            .filter(|folder| folder.is_absolute())
    };
    let Some(home) = folder_in("HOME") else {
        return Vec::new();
    };
    let nvm = folder_in("NVM_DIR").unwrap_or_else(|| home.join(".nvm"));
    BIN_FOLDERS
        .iter()
        .map(|folder| {
            folder
                .variable
                .and_then(folder_in)
                .unwrap_or_else(|| home.join(folder.in_home))
                .join(folder.bin)
        })
        .filter(|folder| folder.is_dir())
        .chain(nvm_default_bin(&nvm))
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
