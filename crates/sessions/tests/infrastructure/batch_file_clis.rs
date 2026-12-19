//! Claude and Codex installed by npm on Windows: `claude.cmd` and `codex.cmd`, batch files
//! `cmd.exe` runs, which the PTY starts only with arguments `cmd.exe` reads as they are. With
//! the activity hook, a session starts there too: Claude's hook settings come through a file
//! (`--settings <path>`), Codex's `notify` as TOML literal strings, neither with a `"`.
//!
//! Each batch file here hands its arguments (`%*`) to the fake program beside it, as npm's
//! hands them to `node`.

use std::path::Path;
use std::sync::Arc;

use providers::{ActivityHook, ProviderKindView};
use sessions::CreateSessionCommand;
use test_support::{ScratchDir, scratch_dir};

use crate::support::{App, CollectedOutput};

/// `<name>.cmd` in `bin`, running the fake program playing `role` (installed beside it as
/// `<name>-program`) with its arguments.
fn batch_file_cli(bin: &ScratchDir, name: &str, role: &str) {
    let program = format!("{name}-program");
    test_support::fake_program(bin.path(), &program, role);
    bin.write(
        &format!("{name}.cmd"),
        format!(
            "@echo off\r\n\"%~dp0{}\" %*\r\n",
            test_support::program_file_name(&program)
        ),
    );
}

/// A path without the `\\?\` of a canonical Windows path (what a user's data folder looks like).
fn plain(path: &Path) -> std::path::PathBuf {
    let text = path.display().to_string();
    std::path::PathBuf::from(text.trim_start_matches(r"\\?\"))
}

fn hook_with_settings_in(data: &ScratchDir) -> (ActivityHook, std::path::PathBuf) {
    let file = plain(data.path()).join("hooks").join("claude-1.json");
    let hook = ActivityHook::new(
        plain(data.path()).join(test_support::program_file_name("tack-hook")),
        plain(data.path()).join("hooks.sock"),
    )
    .expect("valid hook")
    .with_settings_file(file.clone())
    .expect("valid file");
    (hook, file)
}

fn create(app: &App, provider: ProviderKindView) -> Arc<CollectedOutput> {
    let output = Arc::new(CollectedOutput::default());
    app.sessions
        .create_session
        .handle(
            CreateSessionCommand {
                project_id: app.project_id.clone(),
                provider,
                name: Some("Fix login".to_owned()),
                worktree: None,
                // Wide: ConPTY wraps a line at the terminal's width.
                cols: 1000,
                rows: 24,
                launch_options: None,
            },
            output.clone(),
        )
        .expect("the session starts");
    output
}

#[test]
#[cfg_attr(not(windows), ignore = "Windows only: batch files run through cmd.exe")]
fn claude_from_npms_batch_file_starts_with_its_hook_settings_in_a_file() {
    let bin = scratch_dir();
    batch_file_cli(&bin, "claude", "claude-args");
    let data = scratch_dir();
    let (hook, file) = hook_with_settings_in(&data);
    let app = App::start_in(bin, hook);

    let output = create(&app, ProviderKindView::Claude);

    let args = output.wait_for_line_starting("args=");
    assert!(
        args.ends_with(&format!("--name Fix login --settings {}", file.display())),
        "{args}"
    );
    let settings: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file).expect("settings file"))
            .expect("JSON settings");
    assert!(settings["hooks"]["Stop"].is_array(), "{settings}");
}

#[test]
#[cfg_attr(not(windows), ignore = "Windows only: batch files run through cmd.exe")]
fn codex_from_npms_batch_file_starts_with_its_notify_override() {
    let bin = scratch_dir();
    batch_file_cli(&bin, "codex", "codex-session");
    let data = scratch_dir();
    let (hook, _) = hook_with_settings_in(&data);
    let program = hook.program().display().to_string();
    let app = App::start_in(bin, hook);

    let output = create(&app, ProviderKindView::Codex);

    let started = output.wait_for_line_starting("pid=");
    let (_, args) = started.split_once(" args=").expect("pid and args");
    assert_eq!(args, format!("-c notify=['{program}','codex']"));
}
