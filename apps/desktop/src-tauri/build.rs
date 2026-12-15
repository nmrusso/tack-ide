#[expect(
    clippy::expect_used,
    reason = "a build script reports failure by panicking"
)]
fn main() {
    // `preview` is an inlined plugin with one command, `pick`: the only call a previewed page
    // may make (`capabilities/preview.json` grants `preview:allow-pick` to preview webviews on
    // loopback origins). Inlined, it gets its ACL permission without an app ACL manifest, so
    // the app's own commands need no capability entries: they are bound to the app's webviews
    // in `webview_authority`.
    tauri_build::try_build(tauri_build::Attributes::new().plugin(
        "preview",
        tauri_build::InlinedPlugin::new().commands(&["pick"]),
    ))
    .expect("tauri build");
}
