//! In-app updates: on only for an AppImage, a macOS `.app` or an app the Windows installer
//! installed, of a build that carries the updater key and endpoint; off, the commands answer without touching the network. The download progress
//! is throttled. The release's manifest (`scripts/updater-manifest.sh`) names an update for every
//! platform the updater asks for.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};
use tack_ide_lib::bindings::specta_builder;
use tack_ide_lib::updater::{
    AppUpdates, DownloadProgressThrottle, Installation, PendingUpdate, UpdateDownloadProgress,
    UpdateError, UpdaterSettings,
};
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::utils::config::BundleType;
use tauri::webview::InvokeRequest;
use tauri::{WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_updater::RemoteRelease;
use test_support::scratch_dir;

const PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IFRFU1QK";
const ENDPOINT: &str = "https://releases.example.org/latest.json";
const APPIMAGE: &str = "/home/user/Apps/Tack_IDE.AppImage";
const MAC_APP_EXE: &str = "/Applications/Tack IDE.app/Contents/MacOS/tack-ide";

fn built() -> Option<UpdaterSettings> {
    UpdaterSettings::from_parts(Some(PUBKEY), Some(ENDPOINT))
}

#[test]
fn a_build_with_key_and_endpoint_has_updater_settings() {
    let settings = built().expect("settings");

    assert_eq!(settings.pubkey(), PUBKEY);
    assert_eq!(settings.endpoint().as_str(), ENDPOINT);
}

#[test]
fn without_a_key_the_updater_is_off() {
    assert_eq!(UpdaterSettings::from_parts(None, Some(ENDPOINT)), None);
    assert_eq!(
        UpdaterSettings::from_parts(Some("  "), Some(ENDPOINT)),
        None
    );
}

#[test]
fn without_an_endpoint_the_updater_is_off() {
    assert_eq!(UpdaterSettings::from_parts(Some(PUBKEY), None), None);
    assert_eq!(UpdaterSettings::from_parts(Some(PUBKEY), Some("")), None);
}

#[test]
fn an_endpoint_that_is_not_an_https_url_turns_the_updater_off() {
    assert_eq!(
        UpdaterSettings::from_parts(Some(PUBKEY), Some("not a url")),
        None
    );
    assert_eq!(
        UpdaterSettings::from_parts(
            Some(PUBKEY),
            Some("http://releases.example.org/latest.json")
        ),
        None
    );
}

#[test]
fn a_local_build_carries_no_updater_settings() {
    // The gate builds without `TACK_UPDATER_PUBKEY` / `TACK_UPDATER_ENDPOINT`.
    if option_env!("TACK_UPDATER_PUBKEY").is_none() {
        assert_eq!(UpdaterSettings::of_build(), None);
    }
}

fn appimage() -> Installation {
    Installation::of(
        Some(OsStr::new(APPIMAGE)),
        Some(Path::new("/tmp/.mount_x/usr/bin/tack-ide")),
    )
}

#[test]
fn an_appimage_is_an_installation_the_app_updates() {
    assert_eq!(appimage(), Installation::AppImage);
}

#[test]
fn a_mac_app_bundle_is_an_installation_the_app_updates() {
    assert_eq!(
        Installation::of(None, Some(Path::new(MAC_APP_EXE))),
        Installation::MacApp
    );
    assert_eq!(
        Installation::of(
            Some(OsStr::new("")),
            Some(Path::new(
                "/Users/me/Applications/Tack IDE.app/Contents/MacOS/tack-ide"
            ))
        ),
        Installation::MacApp
    );
}

#[test]
fn an_app_the_windows_installer_installed_is_an_installation_the_app_updates() {
    // The bundler writes the bundle into the executable it puts in the NSIS installer.
    assert_eq!(
        Installation::of_windows_bundle(Some(BundleType::Nsis)),
        Installation::WindowsInstaller
    );
    assert!(Installation::WindowsInstaller.updates_in_app());
}

#[test]
fn a_windows_executable_the_installer_did_not_install_is_not() {
    // A development build carries no bundle; no `.msi` is released.
    for bundle in [None, Some(BundleType::Msi)] {
        assert_eq!(
            Installation::of_windows_bundle(bundle.clone()),
            Installation::Unmanaged,
            "{bundle:?}"
        );
    }
}

#[test]
fn a_windows_install_of_a_build_with_settings_has_the_updater_on() {
    assert_eq!(
        UpdaterSettings::for_this_run(built(), Installation::WindowsInstaller),
        built()
    );
    assert_eq!(
        UpdaterSettings::for_this_run(None, Installation::WindowsInstaller),
        None
    );
}

#[test]
fn an_executable_outside_an_appimage_or_an_app_bundle_is_not() {
    for executable in [
        "/usr/bin/tack-ide",
        "/work/target/release/tack-ide",
        "/Applications/Tack IDE.app/Contents/Resources/tack-ide",
        "/Applications/Contents/MacOS/tack-ide",
        "/Applications/Tack IDE/Contents/MacOS/tack-ide",
    ] {
        assert_eq!(
            Installation::of(Some(OsStr::new("")), Some(Path::new(executable))),
            Installation::Unmanaged,
            "{executable}"
        );
    }
    assert_eq!(Installation::of(None, None), Installation::Unmanaged);
}

#[test]
fn not_running_from_an_appimage_or_an_app_bundle_the_updater_is_off() {
    assert_eq!(
        UpdaterSettings::for_this_run(built(), Installation::Unmanaged),
        None
    );
}

#[test]
fn an_appimage_without_updater_settings_has_the_updater_off() {
    assert_eq!(UpdaterSettings::for_this_run(None, appimage()), None);
    assert_eq!(
        UpdaterSettings::for_this_run(None, Installation::MacApp),
        None
    );
}

#[test]
fn an_appimage_of_a_build_with_settings_has_the_updater_on() {
    assert_eq!(UpdaterSettings::for_this_run(built(), appimage()), built());
}

#[test]
fn a_mac_app_of_a_build_with_settings_has_the_updater_on() {
    assert_eq!(
        UpdaterSettings::for_this_run(built(), Installation::MacApp),
        built()
    );
}

#[test]
fn the_settings_configure_the_updater_plugin() {
    let mut config = tauri::Config::default();

    built().expect("settings").configure(&mut config);

    assert_eq!(
        config.plugins.0.get("updater"),
        Some(&json!({
            "pubkey": PUBKEY,
            "endpoints": [ENDPOINT],
            // The signature must name the version announced.
            "requireSignedVersion": true,
        }))
    );
}

#[test]
fn the_updater_plugin_reads_that_a_signed_version_is_required() {
    let mut config = tauri::Config::default();
    built().expect("settings").configure(&mut config);
    let written = config.plugins.0.remove("updater").expect("written");

    let read: tauri_plugin_updater::Config =
        serde_json::from_value(written).expect("the plugin's settings");

    assert!(read.require_signed_version);
    assert!(!read.dangerous_insecure_transport_protocol);
}

fn app_window() -> WebviewWindow<MockRuntime> {
    let handlers = specta_builder::<MockRuntime>();
    let app = mock_builder()
        .manage(AppUpdates::disabled())
        .invoke_handler(handlers.invoke_handler())
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("mock webview builds")
}

fn invoke(window: &WebviewWindow<MockRuntime>, cmd: &str, body: Value) -> Result<Value, Value> {
    get_ipc_response(
        window,
        InvokeRequest {
            cmd: cmd.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: crate::APP_URL.parse().expect("valid url"),
            body: InvokeBody::Json(body),
            headers: tauri::http::HeaderMap::default(),
            invoke_key: INVOKE_KEY.to_owned(),
        },
    )
    .map(|reply| reply.deserialize::<Value>().expect("json reply"))
}

#[test]
fn with_updates_off_a_check_finds_nothing() {
    let window = app_window();

    let reply = invoke(&window, "check_for_update", json!({})).expect("checked");

    assert_eq!(reply, Value::Null);
}

#[test]
fn with_updates_off_install_is_rejected_as_disabled() {
    let window = app_window();

    let error = invoke(
        &window,
        "install_update",
        json!({ "onProgress": "__CHANNEL__:1" }),
    )
    .expect_err("disabled");

    assert_eq!(error["kind"], "disabled");
}

#[test]
fn disabled_updates_are_not_enabled() {
    assert!(!AppUpdates::disabled().is_enabled());
}

fn progress(downloaded: u64, total: Option<u64>) -> UpdateDownloadProgress {
    UpdateDownloadProgress {
        downloaded_bytes: downloaded,
        total_bytes: total,
    }
}

#[test]
fn download_progress_is_reported_once_per_percent() {
    let mut throttle = DownloadProgressThrottle::default();
    let total = Some(1000);

    // 1% of 1000 bytes: a report every 10 bytes past the last one.
    assert_eq!(throttle.chunk(4, total), Some(progress(4, total)));
    assert_eq!(throttle.chunk(4, total), None);
    assert_eq!(throttle.chunk(6, total), Some(progress(14, total)));
    assert_eq!(throttle.chunk(9, total), None);
    assert_eq!(throttle.chunk(1, total), Some(progress(24, total)));
}

#[test]
fn the_last_chunk_is_always_reported() {
    let mut throttle = DownloadProgressThrottle::default();
    let total = Some(1000);

    throttle.chunk(995, total);

    assert_eq!(throttle.chunk(5, total), Some(progress(1000, total)));
}

#[test]
fn without_a_total_progress_is_reported_once_per_mebibyte() {
    let mut throttle = DownloadProgressThrottle::default();
    let mib = DownloadProgressThrottle::UNKNOWN_TOTAL_STEP;
    let half = usize::try_from(mib / 2).expect("fits");

    assert_eq!(throttle.chunk(half, None), Some(progress(mib / 2, None)));
    assert_eq!(throttle.chunk(half, None), None);
    assert_eq!(
        throttle.chunk(half, None),
        Some(progress(mib * 3 / 2, None))
    );
}

#[test]
fn a_second_install_while_one_runs_is_busy() {
    let pending = PendingUpdate::<String>::default();
    pending.checked(Some("1.1.0".to_owned()));

    let first = pending.begin_install().expect("first install");
    assert!(matches!(pending.begin_install(), Err(UpdateError::Busy)));

    drop(first);
    assert!(pending.begin_install().is_ok(), "free again once it ended");
}

#[test]
fn a_check_during_an_install_keeps_the_release_being_installed() {
    let pending = PendingUpdate::<String>::default();
    pending.checked(Some("1.1.0".to_owned()));

    let installing = pending.begin_install().expect("install");
    pending.checked(None);
    pending.checked(Some("1.2.0".to_owned()));
    assert_eq!(installing.update(), Some("1.1.0".to_owned()));
    assert_eq!(pending.found(), Some("1.1.0".to_owned()));
    drop(installing);

    pending.checked(None);
    assert_eq!(
        pending.found(),
        None,
        "checks count again after the install"
    );
}

#[test]
fn an_installed_release_is_no_longer_pending() {
    let pending = PendingUpdate::<String>::default();
    let installing = pending.begin_install().expect("install");
    installing.remember(Some("1.1.0".to_owned()));
    assert_eq!(installing.update(), Some("1.1.0".to_owned()));

    installing.installed();

    assert_eq!(pending.found(), None);
    assert!(pending.begin_install().is_ok());
}

/// `latest.json` as the release writes it, from signatures named like the release's assets.
fn release_manifest(version: &str) -> Value {
    let signatures = scratch_dir();
    signatures.write(
        &format!("tack-ide_{version}_amd64.AppImage.sig"),
        "appimage signature",
    );
    signatures.write(
        &format!("tack-ide_{version}_universal.app.tar.gz.sig"),
        "app signature",
    );
    signatures.write(
        &format!("tack-ide_{version}_x64-setup.exe.sig"),
        "setup signature",
    );
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/updater-manifest.sh");
    let output = Command::new("sh")
        .arg(script)
        .arg(version)
        .arg("https://releases.example.org/v1.2.0")
        .arg(signatures.path())
        .env("NOTES", "What changed")
        .env("PUB_DATE", "2026-12-01T10:00:00Z")
        .output()
        .expect("sh (the script needs jq)");
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).expect("json")
}

/// The update the app's updater takes from `manifest` on `target` (`<os>-<arch>[-<bundle>]`).
fn update_for(manifest: &Value, target: &str) -> (String, String) {
    let release: RemoteRelease = serde_json::from_value(manifest.clone()).expect("a release");
    (
        release.download_url(target).expect("a url").to_string(),
        release.signature(target).expect("a signature").clone(),
    )
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_release_manifest_offers_macs_the_universal_app_archive() {
    let manifest = release_manifest("1.2.0");
    let app = (
        "https://releases.example.org/v1.2.0/tack-ide_1.2.0_universal.app.tar.gz".to_owned(),
        "app signature".to_owned(),
    );

    // The updater asks for `<os>-<arch>-app` first, then `<os>-<arch>`.
    for target in [
        "darwin-aarch64-app",
        "darwin-aarch64",
        "darwin-x86_64-app",
        "darwin-x86_64",
    ] {
        assert_eq!(update_for(&manifest, target), app, "{target}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_release_manifest_offers_linux_the_appimage() {
    let manifest = release_manifest("1.2.0");
    let appimage = (
        "https://releases.example.org/v1.2.0/tack-ide_1.2.0_amd64.AppImage".to_owned(),
        "appimage signature".to_owned(),
    );

    for target in ["linux-x86_64-appimage", "linux-x86_64"] {
        assert_eq!(update_for(&manifest, target), appimage, "{target}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_release_manifest_offers_windows_the_installer() {
    let manifest = release_manifest("1.2.0");
    let setup = (
        "https://releases.example.org/v1.2.0/tack-ide_1.2.0_x64-setup.exe".to_owned(),
        "setup signature".to_owned(),
    );

    // An app installed by the NSIS installer asks for `windows-x86_64-nsis` first.
    for target in ["windows-x86_64-nsis", "windows-x86_64"] {
        assert_eq!(update_for(&manifest, target), setup, "{target}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_release_manifest_names_the_version_notes_and_date() {
    let manifest = release_manifest("1.2.0");

    assert_eq!(manifest["version"], "1.2.0");
    assert_eq!(manifest["notes"], "What changed");
    assert_eq!(manifest["pub_date"], "2026-12-01T10:00:00Z");
    let platforms = manifest["platforms"].as_object().expect("platforms");
    let mut names: Vec<&str> = platforms.keys().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "darwin-aarch64",
            "darwin-aarch64-app",
            "darwin-x86_64",
            "darwin-x86_64-app",
            "linux-x86_64",
            "linux-x86_64-appimage",
            "windows-x86_64",
            "windows-x86_64-nsis",
        ]
    );
}

#[test]
fn a_manifest_without_a_platform_s_signature_is_not_written() {
    let signatures = scratch_dir();
    signatures.write("tack-ide_1.2.0_amd64.AppImage.sig", "appimage signature");
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/updater-manifest.sh");

    let output = Command::new("sh")
        .arg(script)
        .arg("1.2.0")
        .arg("https://releases.example.org/v1.2.0")
        .arg(signatures.path())
        .output()
        .expect("sh");

    assert!(!output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
}
