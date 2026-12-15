//! The committed `apps/desktop/ui/src/bindings.ts` is exactly what the registered commands
//! generate, so `tsc` in the UI never runs against a stale contract.
//!
//! With `TACK_UPDATE_BINDINGS=1` (root script `pnpm bindings`) the check rewrites the file
//! instead, headless: regenerating never needs the app to run.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::fs;
use std::path::Path;

use tack_ide_lib::bindings::{bindings_path, export_bindings, specta_builder};
use test_support::scratch_dir;

/// Set to `1` to rewrite the committed bindings instead of checking them.
const UPDATE_VARIABLE: &str = "TACK_UPDATE_BINDINGS";

fn update_requested() -> bool {
    std::env::var_os(UPDATE_VARIABLE).is_some_and(|value| value == "1")
}

/// Checks `path` against `generated`, or rewrites it when `update` is set. The error is the
/// message a stale file reports.
fn sync_bindings(path: &Path, generated: &str, update: bool) -> Result<(), String> {
    if update {
        return fs::write(path, generated)
            .map_err(|error| format!("cannot write {}: {error}", path.display()));
    }
    let committed = fs::read_to_string(path).unwrap_or_default();
    if committed == generated {
        Ok(())
    } else {
        Err(stale_message(path))
    }
}

fn stale_message(path: &Path) -> String {
    format!(
        "{} is stale: run `pnpm bindings` from the repository root to regenerate it \
         ({UPDATE_VARIABLE}=1 on this test), then commit it",
        path.display()
    )
}

fn generated() -> String {
    let scratch = scratch_dir();
    let path = scratch.path().join("bindings.ts");
    export_bindings(&specta_builder::<tauri::Wry>(), &path).expect("bindings export");
    fs::read_to_string(&path).expect("exported bindings")
}

#[test]
fn bindings_path_is_the_ui_source_root() {
    let path = bindings_path();
    assert!(
        path.ends_with("apps/desktop/ui/src/bindings.ts"),
        "{}",
        path.display()
    );
}

#[test]
fn generated_bindings_expose_ping() {
    let text = generated();
    assert!(text.contains("ping"), "no `ping` in:\n{text}");
    assert!(
        text.contains("export const commands"),
        "no `commands` in:\n{text}"
    );
}

#[test]
fn committed_bindings_match_the_registered_commands() {
    let outcome = sync_bindings(&bindings_path(), &generated(), update_requested());
    assert!(outcome.is_ok(), "{}", outcome.unwrap_err());
}

#[test]
fn stale_bindings_name_the_regeneration_command() {
    let scratch = scratch_dir();
    let path = scratch.write("bindings.ts", "// stale");

    let outcome = sync_bindings(&path, "// fresh", false);

    let message = outcome.expect_err("stale bindings are reported");
    assert!(message.contains("pnpm bindings"), "{message}");
    assert_eq!(
        fs::read_to_string(&path).expect("bindings"),
        "// stale",
        "a check never writes"
    );
}

#[test]
fn an_update_run_rewrites_the_bindings_byte_for_byte() {
    let scratch = scratch_dir();
    let path = scratch.write("bindings.ts", "// stale");
    let fresh = generated();

    sync_bindings(&path, &fresh, true).expect("bindings rewritten");

    assert_eq!(fs::read_to_string(&path).expect("bindings"), fresh);
    assert!(sync_bindings(&path, &fresh, false).is_ok());
}
