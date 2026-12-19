//! On Windows, the presentation tests run Tauri's mock runtime, which links functions of Common
//! Controls 6 (`TaskDialogIndirect`): without a manifest asking for that version, Windows loads
//! version 5 and the test program does not start (`STATUS_ENTRYPOINT_NOT_FOUND`). The app gets its
//! manifest from `tauri-build`; the tests of this crate get it here.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc");
    if msvc {
        println!("cargo::rustc-link-arg-tests=/MANIFEST:EMBED");
        println!(
            "cargo::rustc-link-arg-tests=/MANIFESTDEPENDENCY:type='win32' \
             name='Microsoft.Windows.Common-Controls' version='6.0.0.0' \
             processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'"
        );
    }
}
