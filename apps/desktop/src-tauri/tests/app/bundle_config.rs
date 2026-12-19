//! What `tauri build` packages (`tauri.conf.json`, plus `tauri.bundle.conf.json` for a bundle):
//! "Tack IDE" as `tack-ide`, a `.deb` and an AppImage on Linux, an ad-hoc signed `.app` and `.dmg` on
//! macOS, an NSIS installer for one user on Windows, each with `tack-hook` beside the app's
//! executable, and no updater artifacts: the release workflow signs the updates after the build.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::path::Path;

use serde_json::Value;

fn read_json(relative: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    serde_json::from_str(&std::fs::read_to_string(path).expect("config")).expect("json")
}

fn config() -> Value {
    read_json("tauri.conf.json")
}

/// What a bundle build adds to `config()` (`tauri build --config`).
fn bundle_config() -> Value {
    read_json("tauri.bundle.conf.json")
}

fn has_extension(path: &str, extension: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|found| found == extension)
}

/// `tack-hook` as a sidecar: staged as `binaries/tack-hook-<target triple>`, installed beside
/// the app's executable (`/usr/bin` in the `.deb` and the AppImage, `Contents/MacOS` in the `.app`).
const HOOK_SIDECAR: &str = "binaries/tack-hook";

#[test]
fn the_app_is_named_tack_ide() {
    let config = config();

    assert_eq!(config["productName"], "Tack IDE");
    assert_eq!(config["mainBinaryName"], "tack-ide");
    assert_eq!(config["identifier"], "io.github.nmrusso.tack-ide");
}

#[test]
fn the_main_window_is_titled_tack_ide() {
    let windows = config()["app"]["windows"].clone();
    let main = windows
        .as_array()
        .and_then(|windows| windows.iter().find(|window| window["label"] == "main"))
        .cloned()
        .expect("the main window");

    assert_eq!(main["title"], "Tack IDE");
}

#[test]
fn every_window_of_the_app_s_ui_is_served_over_one_scheme() {
    // The diff's window, which the UI makes, takes WebView2's default (`http://tauri.localhost`):
    // the main window keeps it too, so the one origin the navigation guard allows serves both.
    let windows = config()["app"]["windows"].clone();

    for window in windows.as_array().expect("the windows") {
        assert!(window.get("useHttpsScheme").is_none(), "{window}");
    }
}

#[test]
fn both_a_deb_and_an_appimage_are_built() {
    assert_eq!(
        config()["bundle"]["targets"],
        serde_json::json!(["deb", "appimage"])
    );
}

#[test]
fn every_bundle_carries_the_hook_beside_the_app() {
    assert_eq!(
        bundle_config()["bundle"]["externalBin"],
        serde_json::json!([HOOK_SIDECAR])
    );
}

#[test]
fn a_build_that_bundles_nothing_needs_no_staged_hook() {
    // `tauri-build` copies each sidecar into the target dir and fails when it is not staged, so
    // the sidecar is only in the configuration a bundle build adds: `cargo build`, `cargo test`
    // and `tauri dev` run without it.
    assert!(config()["bundle"]["externalBin"].is_null());
}

#[test]
fn the_hook_is_installed_once_in_the_linux_packages() {
    // The sidecar is the hook's only source: a file entry would install a second copy.
    let linux = &config()["bundle"]["linux"];

    assert!(linux["deb"]["files"].is_null(), "{linux}");
    assert!(linux["appimage"]["files"].is_null(), "{linux}");
}

#[test]
fn the_desktop_package_builds_its_bundles_with_the_hook() {
    let package = read_json("../package.json");
    let build = package["scripts"]["build"].as_str().expect("build script");

    assert_eq!(
        build,
        "tauri build --config src-tauri/tauri.bundle.conf.json"
    );
}

#[test]
fn the_mac_app_is_signed_ad_hoc_unless_the_release_has_an_identity() {
    // Apple Silicon runs no unsigned code: without a Developer ID (`APPLE_SIGNING_IDENTITY`,
    // which overrides this), the app and its sidecar are signed ad hoc.
    assert_eq!(config()["bundle"]["macOS"]["signingIdentity"], "-");
}

#[test]
fn the_windows_installer_installs_for_the_user_without_administrator_rights() {
    // `%LOCALAPPDATA%\Tack IDE`, registered under `HKCU`: no UAC prompt, and the in-app updater
    // runs the next installer as the same user.
    assert_eq!(
        config()["bundle"]["windows"]["nsis"]["installMode"],
        "currentUser"
    );
}

#[test]
fn the_windows_installer_fetches_webview2_only_when_it_is_missing() {
    // The bootstrapper is downloaded at install time, and only where WebView2 is not installed
    // (Windows 11 and an up-to-date Windows 10 have it): the installer stays small.
    assert_eq!(
        config()["bundle"]["windows"]["webviewInstallMode"],
        serde_json::json!({ "type": "downloadBootstrapper", "silent": true })
    );
}

#[test]
fn the_build_stages_the_hook_before_bundling() {
    let before = config()["build"]["beforeBuildCommand"]
        .as_str()
        .expect("beforeBuildCommand")
        .to_owned();

    assert!(before.contains("stage-tack-hook.sh"), "{before}");
}

#[test]
fn the_menu_entry_lists_the_app_under_development_tools() {
    let bundle = &config()["bundle"];

    assert_eq!(bundle["category"], "DeveloperTool");
    assert!(
        bundle["shortDescription"]
            .as_str()
            .is_some_and(|text| !text.is_empty())
    );
    assert_eq!(bundle["linux"]["deb"]["section"], "devel");
}

#[test]
fn the_build_signs_nothing() {
    // Signing needs the private key, which the build never gets (`release.yml`, the `sign` job).
    let bundle = &config()["bundle"];

    assert!(
        bundle["createUpdaterArtifacts"].is_null() || bundle["createUpdaterArtifacts"] == false,
        "{bundle}"
    );
    assert!(config()["plugins"]["updater"].is_null());
}

/// The sources of `directive` in the app's content security policy.
fn csp_directive(directive: &str) -> Option<String> {
    let config = config();
    let csp = config["app"]["security"]["csp"].as_str().expect("csp");
    csp.split(';')
        .filter_map(|part| part.trim().split_once(' '))
        .find(|(name, _)| *name == directive)
        .map(|(_, sources)| sources.to_owned())
}

#[test]
fn the_page_submits_nowhere_embeds_nothing_and_keeps_its_base_url() {
    for directive in ["form-action", "base-uri", "object-src", "frame-ancestors"] {
        assert_eq!(
            csp_directive(directive).as_deref(),
            Some("'none'"),
            "{directive}"
        );
    }
}

#[test]
fn scripts_come_from_the_app_only() {
    assert_eq!(csp_directive("default-src").as_deref(), Some("'self'"));
    assert_eq!(csp_directive("script-src"), None);
}

/// The configured icons: each one's path in the config and its width and height in pixels.
fn icons() -> Vec<(String, (u32, u32))> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    config()["bundle"]["icon"]
        .as_array()
        .expect("icons")
        .iter()
        .map(|icon| icon.as_str().expect("a path").to_owned())
        .filter(|path| has_extension(path, "png"))
        .map(|path| {
            let png = std::fs::read(folder.join(&path)).expect("the icon exists");
            // A PNG starts with its signature, then the header chunk: width and height at 16.
            let at = |offset: usize| {
                u32::from_be_bytes(png[offset..offset + 4].try_into().expect("four bytes"))
            };
            (path, (at(16), at(20)))
        })
        .collect()
}

#[test]
fn each_icon_has_the_size_its_name_says() {
    for (path, (width, height)) in icons() {
        assert_eq!(width, height, "{path}");
        let expected = match width {
            512 => "icons/icon.png".to_owned(),
            size => format!("icons/{size}x{size}.png"),
        };
        assert_eq!(path, expected);
    }
}

#[test]
fn the_packages_install_every_usual_icon_size() {
    // The bundler installs each one in `hicolor/<size>/apps/tack-ide.png`. No `@2x` file: it would
    // file a 256 px icon as `256x256@2`, the place of a 512 px one.
    let mut sizes: Vec<u32> = icons().iter().map(|(_, (width, _))| *width).collect();
    sizes.sort_unstable();

    assert_eq!(sizes, [16, 24, 32, 48, 64, 128, 256, 512]);
}

#[test]
fn the_window_icon_is_a_large_one() {
    // Tauri embeds the first PNG of the list as the icon of every window (X11 shows it).
    assert_eq!(
        icons().first(),
        Some(&("icons/128x128.png".to_owned(), (128, 128)))
    );
}

#[test]
fn the_mac_app_has_an_icon_set() {
    // The macOS bundler takes the `.icns` of the list; the Linux bundlers take the PNGs.
    let icons = config()["bundle"]["icon"].clone();
    let icns: Vec<&str> = icons
        .as_array()
        .expect("icons")
        .iter()
        .filter_map(Value::as_str)
        .filter(|path| has_extension(path, "icns"))
        .collect();
    assert_eq!(icns, ["icons/icon.icns"]);

    let file = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(icns[0])).expect("icns");
    assert_eq!(file.get(..4), Some(&b"icns"[..]));
    let length = u32::from_be_bytes(file[4..8].try_into().expect("four bytes"));
    assert_eq!(usize::try_from(length).ok(), Some(file.len()));
}

#[test]
fn the_windows_app_has_an_icon() {
    // Tauri's build script embeds the `.ico` of the list in the Windows executable, and fails
    // without one.
    let icons = config()["bundle"]["icon"].clone();
    let ico: Vec<&str> = icons
        .as_array()
        .expect("icons")
        .iter()
        .filter_map(Value::as_str)
        .filter(|path| has_extension(path, "ico"))
        .collect();
    assert_eq!(ico, ["icons/icon.ico"]);

    let file = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(ico[0])).expect("ico");
    // An icon directory: reserved 0, type 1 (icon), then how many images it holds.
    assert_eq!(file.get(..4), Some(&[0, 0, 1, 0][..]));
    let images = u16::from_le_bytes(file[4..6].try_into().expect("two bytes"));
    assert!(images >= 1, "{images} images");
}
