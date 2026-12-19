//! The dock finds the app's icon by matching the window's app id to a desktop entry (its
//! `StartupWMClass`, then its file name). The window, the packaged entry and the development
//! entry must name the same id.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
use tack_ide_lib::window_identity::APP_ID;
use test_support::{ScratchDir, scratch_dir};

fn config() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("config")).expect("json")
}

// GTK names the windows on Linux only; elsewhere `set_app_id` does nothing.
#[cfg(target_os = "linux")]
#[test]
fn gtk_names_the_windows_with_the_app_id_whatever_the_executable_is_called() {
    // GTK 3 gives its Wayland windows the program name as their app id. This test binary is not
    // called `tack-ide`.
    tack_ide_lib::window_identity::set_app_id();

    assert_eq!(gtk::glib::prgname().as_deref(), Some(APP_ID));
}

#[test]
fn the_packaged_desktop_entry_names_the_app_id() {
    // Tauri's entry template writes `StartupWMClass=<mainBinaryName>`; a template of our own
    // would have to write it too.
    let config = config();

    assert_eq!(config["mainBinaryName"], APP_ID);
    let linux = &config["bundle"]["linux"];
    assert!(linux["deb"]["desktopTemplate"].is_null(), "{linux}");
}

#[test]
fn gtk_does_not_claim_the_identifier_on_the_session_bus() {
    // It would not change the app id (GTK 3 takes the program name), and it would make a second
    // launch a GTK "remote" that cannot open a window, before `tauri-plugin-single-instance`.
    assert!(config()["app"]["enableGTKAppId"].is_null());
}

/// Runs the development entry's script against `home`, never the user's own folder.
fn dev_entry(home: &ScratchDir, target: &str, action: &str) -> Output {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/dev-desktop-entry.sh");
    Command::new("sh")
        .arg(script)
        .arg(action)
        .env("HOME", home.path())
        .env("XDG_DATA_HOME", home.path())
        .env("CARGO_TARGET_DIR", target)
        .output()
        .expect("sh")
}

fn entry_in(home: &ScratchDir) -> PathBuf {
    home.path().join(format!("applications/{APP_ID}.desktop"))
}

/// The value of `key` in a desktop entry.
fn value<'a>(entry: &'a str, key: &str) -> Option<&'a str> {
    entry
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(name, _)| *name == key)
        .map(|(_, value)| value)
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the development desktop entry is a freedesktop file, for Linux"
)]
fn the_development_entry_names_the_app_id_and_the_development_build() {
    let home = scratch_dir();

    let output = dev_entry(&home, "/work/my target", "install");

    assert!(output.status.success(), "{output:?}");
    let entry = std::fs::read_to_string(entry_in(&home)).expect("entry");
    assert_eq!(value(&entry, "StartupWMClass"), Some(APP_ID));
    assert_eq!(
        value(&entry, "Exec"),
        Some("\"/work/my target/debug/tack-ide\"")
    );
    let icon = value(&entry, "Icon").expect("icon");
    assert!(icon.starts_with(&*home.path().to_string_lossy()), "{icon}");
    assert!(
        std::fs::read_to_string(icon)
            .expect("the icon is there")
            .starts_with("<svg")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the development desktop entry is a freedesktop file, for Linux"
)]
fn removing_the_development_entry_leaves_nothing_behind() {
    let home = scratch_dir();
    let installed = dev_entry(&home, "/work/target", "install");
    assert!(installed.status.success(), "{installed:?}");
    let entry = std::fs::read_to_string(entry_in(&home)).expect("entry");
    let icon = PathBuf::from(value(&entry, "Icon").expect("icon"));

    let removed = dev_entry(&home, "/work/target", "remove");

    assert!(removed.status.success(), "{removed:?}");
    assert!(!entry_in(&home).exists());
    assert!(!icon.exists());
    // Again: nothing to do, not a failure.
    assert!(dev_entry(&home, "/work/target", "remove").status.success());
}

#[test]
fn an_entry_the_script_did_not_write_is_never_touched() {
    let home = scratch_dir();
    let name = format!("applications/{APP_ID}.desktop");
    home.write(&name, "[Desktop Entry]\nName=Mine\n");

    for action in ["install", "remove"] {
        let output = dev_entry(&home, "/work/target", action);

        assert!(!output.status.success(), "{action}: {output:?}");
        assert_eq!(
            std::fs::read_to_string(entry_in(&home)).expect("entry"),
            "[Desktop Entry]\nName=Mine\n"
        );
    }
}

#[test]
fn a_target_folder_an_exec_line_cannot_carry_is_refused() {
    let home = scratch_dir();

    let output = dev_entry(&home, "/work/$(id)", "install");

    assert!(!output.status.success(), "{output:?}");
    assert!(!entry_in(&home).exists());
}
