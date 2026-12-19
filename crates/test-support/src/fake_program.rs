//! The fake program the tests start instead of a real CLI (`claude`, `codex`, `gh`, `git`, a
//! language server): one Rust program (`fakes/`, built by `build.rs`) that plays the role it is
//! installed with, on every platform. Each role is described in `fakes/main.rs`.
//!
//! Installed as `name` in a folder (`name.exe` on Windows, where `PATHEXT` finds it):
//! - on Unix, a symbolic link to a hard link of the program in a folder named after the role
//!   (`<OUT_DIR>/roles/<role>/tack-fake`): the program reads its role from that folder. Never a
//!   fresh copy: executing a file another test thread may still hold open for writing fails with
//!   "text file busy";
//! - on Windows, a copy of the program with its role in `name.role` beside it.
//!
//! The folder of the name it was started as is where it writes what a test reads back
//! (`sleep.pid`, Codex's rollout files), as the scripts wrote next to `$0`.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// Where `build.rs` put the program (empty when it could not build it).
const PROGRAM: &str = env!("TACK_FAKE_PROGRAM");

/// The file name of a program called `name` on this platform: `name.exe` on Windows.
pub fn program_file_name(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

/// Installs the fake program in `dir` as `name`, playing `role`; returns its path.
pub fn fake_program(dir: &Path, name: &str, role: &str) -> PathBuf {
    let program = built_program();
    let installed = dir.join(program_file_name(name));
    fs::create_dir_all(dir).expect("folder of the fake program");
    install(&program, &installed, role);
    installed
}

/// The path of a fake program playing `role`, to start by its path (never looked up by name).
pub fn fake_program_playing(role: &str) -> PathBuf {
    let program = built_program();
    if cfg!(unix) {
        return role_program(&program, role);
    }
    // One copy per role and test program, made once.
    static INSTALLING: Mutex<()> = Mutex::new(());
    let _installing = INSTALLING.lock().unwrap_or_else(PoisonError::into_inner);
    let dir = program
        .parent()
        .expect("the program's folder")
        .join(format!("installed-{}", std::process::id()))
        .join(role);
    let installed = dir.join(program_file_name("tack-fake"));
    if !installed.exists() {
        fs::create_dir_all(&dir).expect("folder of the fake program");
        install(&program, &installed, role);
    }
    installed
}

fn built_program() -> PathBuf {
    if PROGRAM.is_empty() {
        panic!(
            "the fake program of the tests was not built: {}",
            option_env!("TACK_FAKE_PROGRAM_ERROR").unwrap_or("unknown reason")
        );
    }
    PathBuf::from(PROGRAM)
}

/// `<OUT_DIR>/roles/<role>/tack-fake`, a hard link of the program (made once).
fn role_program(program: &Path, role: &str) -> PathBuf {
    let dir = program
        .parent()
        .expect("the program's folder")
        .join("roles")
        .join(role);
    let linked = dir.join(program.file_name().expect("the program's name"));
    if !linked.exists() {
        fs::create_dir_all(&dir).expect("role folder");
        match fs::hard_link(program, &linked) {
            Ok(()) => {}
            // Another test program made it meanwhile.
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => panic!("cannot link the fake program for {role}: {error}"),
        }
    }
    linked
}

#[cfg(unix)]
fn install(program: &Path, installed: &Path, role: &str) {
    std::os::unix::fs::symlink(role_program(program, role), installed)
        .expect("fake program linked");
}

#[cfg(not(unix))]
fn install(program: &Path, installed: &Path, role: &str) {
    fs::copy(program, installed).expect("fake program copied");
    fs::write(installed.with_extension("role"), role).expect("fake program's role");
}

/// A search path of the system's own folders, as a login environment's `PATH`: `/usr/bin:/bin`
/// on Unix; on Windows, whose folders are not fixed, the test's own `PATH`.
pub fn system_search_path() -> String {
    if cfg!(windows) {
        std::env::var("PATH").expect("a PATH")
    } else {
        "/usr/bin:/bin".to_owned()
    }
}

/// `folder` first, then [`system_search_path`].
pub fn search_path_with(folder: &Path) -> String {
    let system = system_search_path();
    std::env::join_paths(
        std::iter::once(folder.to_path_buf()).chain(std::env::split_paths(&system)),
    )
    .expect("a search path")
    .into_string()
    .expect("UTF-8")
}
