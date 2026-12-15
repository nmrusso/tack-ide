//! What `tauri build` packages (`tauri.conf.json`): "Tack IDE" as `tack-ide`, a `.deb` and an
//! AppImage, each with `tack-hook` installed next to the app's executable, a menu entry, and no
//! updater artifacts: the release workflow signs the AppImage after the build.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use serde_json::Value;

fn config() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("config")).expect("json")
}

/// Where the bundle installs the app's executable: `/usr/bin/<mainBinaryName>`.
const HOOK_IN_BUNDLE: &str = "/usr/bin/tack-hook";
const STAGED_HOOK: &str = "binaries/tack-hook";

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
fn both_a_deb_and_an_appimage_are_built() {
    assert_eq!(
        config()["bundle"]["targets"],
        serde_json::json!(["deb", "appimage"])
    );
}

#[test]
fn the_deb_installs_the_hook_next_to_the_app() {
    let config = config();

    assert_eq!(config["mainBinaryName"], "tack-ide");
    assert_eq!(
        config["bundle"]["linux"]["deb"]["files"][HOOK_IN_BUNDLE],
        STAGED_HOOK
    );
}

#[test]
fn the_appimage_carries_the_hook_next_to_the_app() {
    assert_eq!(
        config()["bundle"]["linux"]["appimage"]["files"][HOOK_IN_BUNDLE],
        STAGED_HOOK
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
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    config()["bundle"]["icon"]
        .as_array()
        .expect("icons")
        .iter()
        .map(|icon| {
            let path = icon.as_str().expect("a path").to_owned();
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
