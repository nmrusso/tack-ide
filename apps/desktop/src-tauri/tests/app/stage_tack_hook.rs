//! `scripts/stage-tack-hook.sh` stages `tack-hook` where the bundler takes the sidecar from:
//! `binaries/tack-hook-<target triple>`, one per target, and for a universal macOS build also each
//! architecture's (the app's build script copies those) and the two joined by `lipo`. A Windows
//! target's program is `tack-hook.exe`, staged as `tack-hook-<target triple>.exe`.
//!
//! The script runs from a copy of its folder layout in a scratch dir, with `cargo`, `rustc` and
//! `lipo` replaced by fakes that record what they were asked: nothing is built.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use test_support::unix::PermissionsExt;

use test_support::{ScratchDir, scratch_dir};

/// `cargo build ... --target <triple>`: writes the triple as the built program (`tack-hook.exe`
/// for a Windows target, as cargo names it).
const FAKE_CARGO: &str = r#"#!/bin/sh
target=
while [ $# -gt 0 ]; do
	if [ "$1" = --target ]; then target=$2; shift; fi
	shift
done
[ -n "$target" ] || { echo "no --target" >&2; exit 1; }
case $target in *-windows-*) exe=.exe ;; *) exe= ;; esac
mkdir -p "$CARGO_TARGET_DIR/$target/release"
printf '%s\n' "$target" > "$CARGO_TARGET_DIR/$target/release/tack-hook$exe"
"#;

const FAKE_RUSTC: &str = "#!/bin/sh\nprintf 'rustc 1.0.0\\nhost: riscv64gc-unknown-linux-gnu\\n'\n";

/// `lipo -create <a> <b> -output <out>`: the inputs, joined.
const FAKE_LIPO: &str = r#"#!/bin/sh
[ "$1" = -create ] || exit 1
shift
inputs=
while [ "$1" != -output ]; do inputs="$inputs $1"; shift; done
cat $inputs > "$2"
"#;

struct Layout {
    dir: ScratchDir,
}

impl Layout {
    fn new() -> Self {
        let dir = scratch_dir();
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/stage-tack-hook.sh");
        dir.write(
            "apps/desktop/scripts/stage-tack-hook.sh",
            std::fs::read(script).expect("the script"),
        );
        for (name, body) in [
            ("cargo", FAKE_CARGO),
            ("rustc", FAKE_RUSTC),
            ("lipo", FAKE_LIPO),
        ] {
            let fake = dir.write(&format!("bin/{name}"), body);
            std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755))
                .expect("executable");
        }
        Self { dir }
    }

    fn stage(&self, target_triple: Option<&str>) -> Output {
        let path = format!(
            "{}:{}",
            self.dir.path().join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut command = Command::new("sh");
        command
            .arg(
                self.dir
                    .path()
                    .join("apps/desktop/scripts/stage-tack-hook.sh"),
            )
            .env("PATH", path)
            .env("CARGO_TARGET_DIR", self.dir.path().join("target"))
            .env_remove("TAURI_ENV_TARGET_TRIPLE");
        if let Some(triple) = target_triple {
            command.env("TAURI_ENV_TARGET_TRIPLE", triple);
        }
        command.output().expect("sh")
    }

    /// `name`: `<triple>`, or `<triple>.exe` for a Windows target.
    fn staged(&self, name: &str) -> PathBuf {
        self.dir
            .path()
            .join(format!("apps/desktop/src-tauri/binaries/tack-hook-{name}"))
    }

    fn staged_text(&self, triple: &str) -> String {
        std::fs::read_to_string(self.staged(triple)).expect("staged")
    }

    fn is_executable(&self, triple: &str) -> bool {
        std::fs::metadata(self.staged(triple))
            .is_ok_and(|metadata| metadata.permissions().mode() & 0o111 == 0o111)
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn the_hook_is_staged_under_the_target_triple_of_the_build() {
    let layout = Layout::new();

    let output = layout.stage(Some("x86_64-unknown-linux-gnu"));

    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        layout.staged_text("x86_64-unknown-linux-gnu"),
        "x86_64-unknown-linux-gnu\n"
    );
    assert!(layout.is_executable("x86_64-unknown-linux-gnu"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn run_by_hand_it_stages_the_hook_for_the_host() {
    let layout = Layout::new();

    let output = layout.stage(None);

    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        layout.staged_text("riscv64gc-unknown-linux-gnu"),
        "riscv64gc-unknown-linux-gnu\n"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_universal_mac_build_gets_both_architectures_and_their_union() {
    let layout = Layout::new();

    let output = layout.stage(Some("universal-apple-darwin"));

    assert!(output.status.success(), "{output:?}");
    // The app's build script, run once per architecture, copies that architecture's sidecar.
    for triple in ["aarch64-apple-darwin", "x86_64-apple-darwin"] {
        assert_eq!(layout.staged_text(triple), format!("{triple}\n"));
    }
    // The bundler puts the universal one in the `.app`.
    assert_eq!(
        layout.staged_text("universal-apple-darwin"),
        "aarch64-apple-darwin\nx86_64-apple-darwin\n"
    );
    assert!(layout.is_executable("universal-apple-darwin"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_windows_build_stages_the_hook_s_exe_under_the_bundler_s_name() {
    let layout = Layout::new();

    let output = layout.stage(Some("x86_64-pc-windows-msvc"));

    assert!(output.status.success(), "{output:?}");
    // The bundler takes `tack-hook-<triple>.exe` and installs it as `tack-hook.exe`.
    assert_eq!(
        layout.staged_text("x86_64-pc-windows-msvc.exe"),
        "x86_64-pc-windows-msvc\n"
    );
    assert!(!layout.staged("x86_64-pc-windows-msvc").exists());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_failed_build_stages_nothing() {
    let layout = Layout::new();
    layout.dir.write("bin/cargo", "#!/bin/sh\nexit 101\n");

    let output = layout.stage(Some("x86_64-unknown-linux-gnu"));

    assert!(!output.status.success(), "{output:?}");
    assert!(!layout.staged("x86_64-unknown-linux-gnu").exists());
}
