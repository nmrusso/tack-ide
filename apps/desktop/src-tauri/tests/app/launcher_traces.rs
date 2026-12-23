//! What `pnpm dev`, `tauri dev`, `cargo run` and an AppImage's launcher leave in the app's environment does not reach the
//! programs the app starts.

use std::path::Path;

use tack_ide_lib::launcher_traces::without_launcher_traces;

const APP_DIR: &str = "/work/app/target/debug";

fn cleaned(variables: &[(&str, &str)]) -> Vec<(String, String)> {
    without_launcher_traces(
        variables
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect(),
        Some(Path::new(APP_DIR)),
    )
}

fn owned(variables: &[(&str, &str)]) -> Vec<(String, String)> {
    variables
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: `:`-separated search paths and `LD_LIBRARY_PATH` (Windows: the test below)"
)]
fn a_package_script_leaves_nothing_of_its_run() {
    let variables = cleaned(&[
        ("HOME", "/home/dev"),
        ("npm_lifecycle_event", "dev"),
        ("npm_config_prefix", "/work/app"),
        ("npm_config_dir", "/work/app"),
        ("pnpm_config_verify_deps_before_run", "false"),
        ("INIT_CWD", "/work/app"),
        ("NODE", "/opt/node/bin/node"),
        ("NODE_PATH", "/work/app/node_modules/.pnpm/node_modules"),
        (
            "PATH",
            "/work/app/node_modules/.bin:/opt/pnpm/dist/node-gyp-bin:/opt/node/bin:/usr/bin",
        ),
    ]);

    assert_eq!(
        variables,
        owned(&[("HOME", "/home/dev"), ("PATH", "/opt/node/bin:/usr/bin")])
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: `:`-separated search paths and `LD_LIBRARY_PATH` (Windows: the test below)"
)]
fn cargo_and_tauri_leave_nothing_of_their_run() {
    let variables = cleaned(&[
        ("CARGO", "/opt/rust/bin/cargo"),
        ("CARGO_HOME", "/home/dev/.cargo"),
        ("CARGO_MANIFEST_DIR", "/work/app"),
        ("CARGO_PKG_NAME", "app"),
        ("TAURI_CLI_VERBOSITY", "0"),
        ("TAURI_SIGNING_PRIVATE_KEY_PATH", "/home/dev/key"),
        ("OUT_DIR", "/work/app/target/debug/build/x/out"),
        (
            "LD_LIBRARY_PATH",
            "/work/app/target/debug/deps:/usr/lib/rustlib/x86_64/lib:/opt/cuda/lib",
        ),
        ("GST_PLUGIN_PATH", "/home/dev/.cache/tauri/gstreamer-1.0"),
    ]);

    assert_eq!(
        variables,
        owned(&[
            ("CARGO_HOME", "/home/dev/.cargo"),
            ("TAURI_SIGNING_PRIVATE_KEY_PATH", "/home/dev/key"),
            ("LD_LIBRARY_PATH", "/opt/cuda/lib"),
        ])
    );
}

#[test]
fn an_app_started_by_the_user_keeps_everything() {
    let variables = [
        ("npm_config_registry", "https://registry.example.com"),
        ("NODE_PATH", "/opt/node_modules"),
        ("NODE", "/opt/node"),
        ("OUT_DIR", "/tmp/out"),
        ("LD_LIBRARY_PATH", "/opt/cuda/lib"),
        ("PATH", "/work/node_modules/.bin:/usr/bin"),
    ];

    assert_eq!(cleaned(&variables), owned(&variables));
}

#[test]
#[cfg_attr(
    not(windows),
    ignore = "Windows only: `cargo run` puts its build folders on `PATH` there"
)]
fn on_windows_cargo_and_a_package_script_leave_nothing_of_their_run_on_the_path() {
    let variables = without_launcher_traces(
        owned(&[
            ("USERPROFILE", r"C:\Users\dev"),
            ("npm_lifecycle_event", "dev"),
            ("CARGO_MANIFEST_DIR", r"C:\work\app"),
            (
                "Path",
                concat!(
                    r"C:\work\app\node_modules\.bin;",
                    r"C:\work\app\target\debug\deps;",
                    r"C:\work\app\target\debug;",
                    r"C:\Users\dev\.rustup\toolchains\stable\lib\rustlib\x86_64-pc-windows-msvc\lib;",
                    r"C:\Windows\system32;",
                    r"C:\Users\dev\AppData\Roaming\npm",
                ),
            ),
        ]),
        Some(Path::new(r"C:\work\app\target\debug")),
    );

    assert_eq!(
        variables,
        owned(&[
            ("USERPROFILE", r"C:\Users\dev"),
            (
                "Path",
                r"C:\Windows\system32;C:\Users\dev\AppData\Roaming\npm"
            ),
        ])
    );
}

/// S15; the rule itself: `crates/process/tests/app_image.rs`.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "Linux only: AppImages")]
fn an_appimage_leaves_nothing_of_its_own_and_the_user_s_stays() {
    let variables = cleaned(&[
        ("HOME", "/home/dev"),
        ("APPDIR", "/tmp/.mount_Tack-IAbCdE"),
        ("APPIMAGE", "/home/dev/Applications/Tack-IDE.AppImage"),
        ("ARGV0", "Tack-IDE.AppImage"),
        ("OWD", "/home/dev"),
        ("PYTHONHOME", "/tmp/.mount_Tack-IAbCdE/usr/"),
        ("PYTHONPATH", "/tmp/.mount_Tack-IAbCdE/usr/share/pyshared/:"),
        (
            "LD_LIBRARY_PATH",
            "/tmp/.mount_Tack-IAbCdE/usr/lib/:/opt/cuda/lib",
        ),
        ("PATH", "/tmp/.mount_Tack-IAbCdE/usr/bin/:/usr/bin"),
    ]);

    assert_eq!(
        variables,
        owned(&[
            ("HOME", "/home/dev"),
            ("LD_LIBRARY_PATH", "/opt/cuda/lib"),
            ("PATH", "/usr/bin"),
        ])
    );
}
