//! What an AppImage's launcher adds to the app's environment does not reach what the app starts:
//! the rule, and real children started from an environment like an AppImage's.

#![cfg(target_os = "linux")]

use std::collections::BTreeMap;
use std::fs;
use std::process::Command;
use std::time::Duration;

use process::{BoundedCommand, leave_app_image_out, without_app_image, without_mounted_app_images};
use test_support::scratch_dir;

const APPDIR: &str = "/tmp/.mount_Tack-IAbCdE";

fn owned(variables: &[(&str, &str)]) -> Vec<(String, String)> {
    variables
        .iter()
        .map(|(name, value)| ((*name).to_owned(), value.replace("$A", APPDIR)))
        .collect()
}

/// `variables` (`$A`: the AppImage's folder) in an AppImage, cleaned.
fn cleaned(variables: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut all = owned(&[("APPDIR", "$A")]);
    all.extend(owned(variables));
    without_app_image(all)
}

#[test]
fn the_launchers_own_variables_go() {
    let variables = cleaned(&[
        ("HOME", "/home/dev"),
        ("APPIMAGE", "/home/dev/Applications/Tack-IDE.AppImage"),
        ("ARGV0", "Tack-IDE.AppImage"),
        ("OWD", "/home/dev"),
        ("PYTHONDONTWRITEBYTECODE", "1"),
        ("GTK_THEME", "Adwaita:dark"),
    ]);

    assert_eq!(variables, owned(&[("HOME", "/home/dev")]));
}

#[test]
fn a_variable_that_only_points_into_the_appimage_goes() {
    let variables = cleaned(&[
        ("PYTHONHOME", "$A/usr/"),
        ("GTK_DATA_PREFIX", "$A"),
        ("GTK_EXE_PREFIX", "$A//usr"),
        ("GIO_MODULE_DIR", "$A//usr/lib/gio/modules"),
        ("LD_LIBRARY_PATH", "$A/usr/lib/:$A/usr/lib64/:$A/lib/"),
        (
            "GSETTINGS_SCHEMA_DIR",
            "$A/usr/share/glib-2.0/schemas/:$A//usr/share/glib-2.0/schemas",
        ),
        ("SHELL", "/bin/bash"),
    ]);

    assert_eq!(variables, owned(&[("SHELL", "/bin/bash")]));
}

#[test]
fn the_empty_entry_the_launcher_ends_a_list_with_goes_too() {
    let variables = cleaned(&[
        ("PERLLIB", "$A/usr/share/perl5/:$A/usr/lib/perl5/:"),
        ("PYTHONPATH", "$A/usr/share/pyshared/:"),
        ("LD_LIBRARY_PATH", "$A/usr/lib/:$A/lib64/:"),
        ("PATH", "/home/dev/bin:$A/usr/bin/:$A/sbin/:"),
    ]);

    assert_eq!(variables, owned(&[("PATH", "/home/dev/bin")]));
}

#[test]
fn the_users_folders_stay_in_their_order() {
    let variables = cleaned(&[
        (
            "PATH",
            "/home/dev/.local/bin:$A/usr/bin/:$A/bin/:/usr/local/bin:/usr/bin",
        ),
        ("LD_LIBRARY_PATH", "$A/usr/lib/:/opt/cuda/lib"),
        ("PYTHONPATH", "$A/usr/share/pyshared/:/home/dev/lib"),
        // The user's own empty entries (the current folder) are theirs.
        ("PERLLIB", "$A/usr/lib/perl5/::/home/dev/perl"),
        ("QT_PLUGIN_PATH", "$A/usr/lib/qt5/plugins/:/opt/qt:"),
    ]);

    assert_eq!(
        variables,
        owned(&[
            ("PATH", "/home/dev/.local/bin:/usr/local/bin:/usr/bin"),
            ("LD_LIBRARY_PATH", "/opt/cuda/lib"),
            ("PYTHONPATH", "/home/dev/lib"),
            ("PERLLIB", ":/home/dev/perl"),
            ("QT_PLUGIN_PATH", "/opt/qt:"),
        ])
    );
}

#[test]
fn the_users_data_folders_get_their_order_back() {
    // The GTK hook puts `/usr/share` before the user's list.
    let hooked =
        "$A/usr/share/:$A/usr/share:/usr/share:/home/dev/share:/usr/local/share:/usr/share";
    assert_eq!(
        cleaned(&[("XDG_DATA_DIRS", hooked)]),
        owned(&[(
            "XDG_DATA_DIRS",
            "/home/dev/share:/usr/local/share:/usr/share"
        )])
    );
    assert_eq!(
        cleaned(&[("XDG_DATA_DIRS", "$A/usr/share:/usr/share:")]),
        owned(&[("XDG_DATA_DIRS", "/usr/share:")])
    );
}

#[test]
fn values_that_do_not_point_into_the_appimage_are_untouched() {
    let variables = [
        ("PYTHONHOME", "/opt/python"),
        ("GTK_THEME", "Nordic"),
        ("PYTHONDONTWRITEBYTECODE", "yes"),
        ("LD_LIBRARY_PATH", ":/opt/lib::"),
        ("NEIGHBOUR", "/home/dev/mount_Tack/bin"),
        ("DATABASE_URL", "postgres://dev@localhost:5432/app"),
    ];

    assert_eq!(cleaned(&variables), owned(&variables));
}

#[test]
fn a_mount_left_by_an_appimage_the_app_was_started_from_goes_too() {
    let variables = cleaned(&[
        (
            "PATH",
            "$A/usr/bin/:/usr/bin:/tmp/.mount_Tack-IOlDoLd/usr/bin/:/bin",
        ),
        (
            "LD_LIBRARY_PATH",
            "$A/usr/lib/:/tmp/.mount_Tack-IOlDoLd/usr/lib/:",
        ),
    ]);

    assert_eq!(variables, owned(&[("PATH", "/usr/bin:/bin")]));
}

#[test]
fn nothing_changes_without_an_appdir() {
    let variables = owned(&[
        ("APPIMAGE", "/x.AppImage"),
        ("OWD", "/home/dev"),
        ("GTK_THEME", "Adwaita:dark"),
        ("PYTHONDONTWRITEBYTECODE", "1"),
        ("PATH", "$A/usr/bin:/usr/bin:"),
    ]);
    assert_eq!(without_app_image(variables.clone()), variables);

    for not_a_folder in ["", "/", "relative"] {
        let mut variables = variables.clone();
        variables.push(("APPDIR".to_owned(), not_a_folder.to_owned()));
        assert_eq!(without_app_image(variables.clone()), variables);
    }
}

#[test]
fn a_saved_environment_loses_the_mounts_of_an_appimage_that_is_gone() {
    let saved = owned(&[
        ("PATH", "/home/dev/bin:$A/usr/bin/:/usr/bin"),
        ("PYTHONHOME", "$A/usr/"),
        ("HOME", "/home/dev"),
    ]);

    assert_eq!(
        without_mounted_app_images(saved),
        owned(&[("PATH", "/home/dev/bin:/usr/bin"), ("HOME", "/home/dev")])
    );
}

/// Set for the copy of this test program that plays the app in an AppImage.
const PLAYS_THE_APP: &str = "TACK_TEST_PLAYS_THE_APP";

/// What `env -0` printed.
fn printed(output: &[u8]) -> BTreeMap<String, String> {
    String::from_utf8_lossy(output)
        .split('\0')
        .filter_map(|entry| entry.split_once('='))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect()
}

fn assert_is_the_users(environment: &BTreeMap<String, String>) {
    let leaked: Vec<_> = environment
        .iter()
        .filter(|(_, value)| value.contains(".mount_"))
        .collect();
    assert!(leaked.is_empty(), "{leaked:?}");
    for name in ["APPDIR", "APPIMAGE", "OWD", "PYTHONHOME", "LD_LIBRARY_PATH"] {
        assert_eq!(environment.get(name), None, "{name}");
    }
    assert_eq!(
        environment.get("PATH").map(String::as_str),
        Some("/usr/bin:/bin")
    );
    assert_eq!(environment.get("MINE").map(String::as_str), Some("kept"));
}

/// A child without an environment of its own inherits the app's: a variable that must go has to
/// be removed from the child, not only from a list.
#[test]
fn a_child_that_inherits_the_apps_environment_gets_none_of_the_appimage() {
    let scratch = scratch_dir();
    let started_in = scratch.path().canonicalize().expect("folder");
    let app_dir = started_in.join(".mount_Tack-IAbCdE");
    let usr = app_dir.join("usr");
    fs::create_dir_all(&usr).expect("the AppImage's folder");
    let in_app_dir = |rest: &str| format!("{}{rest}", app_dir.display());
    let status = Command::new(std::env::current_exe().expect("this test program"))
        .args(["--exact", "plays_the_app_in_an_appimage", "--nocapture"])
        .env(PLAYS_THE_APP, "1")
        .env("MINE", "kept")
        .env("APPDIR", &app_dir)
        .env("APPIMAGE", "/x.AppImage")
        .env("OWD", &started_in)
        .env("PYTHONHOME", in_app_dir("/usr/"))
        .env("LD_LIBRARY_PATH", in_app_dir("/usr/lib/:"))
        .env("PATH", in_app_dir("/usr/bin/:/usr/bin:/bin"))
        // `AppRun` starts the app there.
        .current_dir(&usr)
        .status()
        .expect("started");

    assert!(status.success());
}

/// Started by the test above; nothing to do in a normal run.
#[test]
fn plays_the_app_in_an_appimage() {
    if std::env::var_os(PLAYS_THE_APP).is_none() {
        return;
    }
    let bounded = BoundedCommand::new("env", Duration::from_secs(10))
        .arg("-0")
        .run()
        .expect("env ran");
    assert_is_the_users(&printed(&bounded.stdout));

    let mut command = Command::new("env");
    command.arg("-0");
    leave_app_image_out(&mut command);
    assert_is_the_users(&printed(&command.output().expect("env ran").stdout));

    let folder = BoundedCommand::new("pwd", Duration::from_secs(10))
        .run()
        .expect("pwd ran");
    assert_eq!(
        String::from_utf8_lossy(&folder.stdout).trim_end(),
        std::env::var("OWD").expect("where the app was started")
    );

    // The app itself keeps them: the updater and the relaunch read `APPIMAGE`.
    assert_eq!(
        std::env::var("APPIMAGE").ok().as_deref(),
        Some("/x.AppImage")
    );
}
