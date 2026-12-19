//! Builds the fake program the crates' tests start instead of real CLIs (`fakes/`, std only):
//! one Rust program for every platform, where shell scripts ran on Unix only. A build script,
//! not a `[[bin]]` alone: the tests of every crate that depends on `test-support` need it built,
//! and Cargo builds another package's binaries only for that package's own tests.
//!
//! The program's path reaches the helpers as `TACK_FAKE_PROGRAM`. When it cannot be built (a
//! cross-target check without the target's linker), the reason is in `TACK_FAKE_PROGRAM_ERROR`
//! and a test that needs it fails with it.

#![expect(
    clippy::expect_used,
    reason = "a build script fails loudly when Cargo does not set what it always sets"
)]

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=fakes");
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let target = env::var("TARGET").expect("cargo sets TARGET");
    let windows = env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows");
    let program = out_dir.join(if windows {
        "tack-fake.exe"
    } else {
        "tack-fake"
    });
    // The links each role is started through (`fake_program`) point at the program built
    // before: a new one starts them anew.
    let _ = fs::remove_dir_all(out_dir.join("roles"));
    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let flags = env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    let output = Command::new(rustc)
        .args([
            "--edition",
            "2024",
            "--crate-type",
            "bin",
            "--crate-name",
            "tack_fake",
        ])
        .args([
            "-C",
            "opt-level=1",
            "-C",
            "debuginfo=0",
            "--cap-lints",
            "warn",
        ])
        .args(["--target", &target])
        .args(flags.split('\x1f').filter(|flag| !flag.is_empty()))
        .arg("-o")
        .arg(&program)
        .arg("fakes/main.rs")
        .output();
    match output {
        Ok(output) if output.status.success() => {
            println!("cargo::rustc-env=TACK_FAKE_PROGRAM={}", program.display());
        }
        Ok(output) => fail(&format!(
            "rustc failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
                .lines()
                .take(20)
                .collect::<Vec<_>>()
                .join(" / ")
        )),
        Err(error) => fail(&format!("rustc did not start: {error}")),
    }
}

fn fail(reason: &str) {
    println!("cargo::warning=the fake program of the tests is not built: {reason}");
    println!("cargo::rustc-env=TACK_FAKE_PROGRAM=");
    println!(
        "cargo::rustc-env=TACK_FAKE_PROGRAM_ERROR={}",
        reason.replace('\n', " ")
    );
}
