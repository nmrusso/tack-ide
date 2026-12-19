use std::path::PathBuf;

use providers::VersionProbeError;
use serde_json::json;

use crate::fakes::{fixture, list};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn lists_every_provider_with_its_path_and_version() {
    let fixture = fixture();
    fixture
        .locator
        .install("claude", Ok("2.1.346 (Claude Code)"));
    fixture.locator.install("codex", Ok("codex-cli 0.169.0"));

    assert_eq!(
        list(&fixture),
        vec![
            json!({
                "kind": "claude",
                "status": {
                    "state": "available",
                    "binaryPath": "/fake/bin/claude",
                    "version": "2.1.346 (Claude Code)",
                },
                "cliCompatibility": { "state": "tested", "testedRange": "2.1.x" },
            }),
            json!({
                "kind": "codex",
                "status": {
                    "state": "available",
                    "binaryPath": "/fake/bin/codex",
                    "version": "codex-cli 0.169.0",
                },
                "cliCompatibility": { "state": "tested", "testedRange": "0.169.x" },
            }),
        ]
    );
}

#[test]
fn a_provider_not_on_path_is_not_installed_and_never_asked_its_version() {
    let fixture = fixture();
    fixture.locator.install("codex", Ok("codex-cli 0.169.0"));

    let providers = list(&fixture);

    assert_eq!(
        providers[0],
        json!({
            "kind": "claude",
            "status": { "state": "notInstalled" },
            "cliCompatibility": { "state": "unknown", "testedRange": "2.1.x" },
        })
    );
    assert_eq!(providers[1]["status"]["state"], json!("available"));
    assert_eq!(
        fixture.locator.version_calls(),
        [PathBuf::from("/fake/bin/codex")]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_provider_whose_version_times_out_or_fails_is_unresponsive() {
    let fixture = fixture();
    fixture.locator.install(
        "claude",
        Err(|| VersionProbeError::TimedOut { millis: 3000 }),
    );
    fixture.locator.install(
        "codex",
        Err(|| VersionProbeError::Exited("exit status: 3".to_owned())),
    );

    let providers = list(&fixture);

    assert_eq!(
        providers,
        vec![
            json!({
                "kind": "claude",
                "status": { "state": "unresponsive", "binaryPath": "/fake/bin/claude" },
                "cliCompatibility": { "state": "unknown", "testedRange": "2.1.x" },
            }),
            json!({
                "kind": "codex",
                "status": { "state": "unresponsive", "binaryPath": "/fake/bin/codex" },
                "cliCompatibility": { "state": "unknown", "testedRange": "0.169.x" },
            }),
        ]
    );
}

#[test]
fn a_cli_outside_the_tested_range_is_untested_with_the_version_it_runs() {
    let fixture = fixture();
    fixture.locator.install("claude", Ok("2.2.0 (Claude Code)"));
    fixture.locator.install("codex", Ok("codex-cli 0.170.1"));

    let providers = list(&fixture);

    assert_eq!(
        providers[0]["cliCompatibility"],
        json!({ "state": "untested", "version": "2.2.0", "testedRange": "2.1.x" })
    );
    assert_eq!(
        providers[1]["cliCompatibility"],
        json!({ "state": "untested", "version": "0.170.1", "testedRange": "0.169.x" })
    );
    // Untested still runs sessions: the notice is informative only.
    assert_eq!(providers[0]["status"]["state"], json!("available"));
    assert_eq!(providers[1]["status"]["state"], json!("available"));
}

#[test]
fn a_cli_inside_the_tested_range_is_tested_whatever_its_patch() {
    let fixture = fixture();
    fixture.locator.install("claude", Ok("2.1.0 (Claude Code)"));
    fixture.locator.install("codex", Ok("codex-cli 0.169.42"));

    let providers = list(&fixture);

    assert_eq!(providers[0]["cliCompatibility"]["state"], json!("tested"));
    assert_eq!(providers[1]["cliCompatibility"]["state"], json!("tested"));
}
