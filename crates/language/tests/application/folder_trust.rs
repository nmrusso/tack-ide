//! Servers that run workspace code start only in a folder the user trusts; the others start
//! anywhere. Trust taken back stops them, even one that was still starting.

use std::sync::Arc;
use std::thread;

use language::{LanguageId, LanguageServerPreferences, LanguageServerSpec};
use projects::{ProjectClosed, ProjectId, ProjectOpened, ProjectTrustChanged};
use serde_json::json;
use shared::{BroadcastEventBus, EventBus};
use std::time::Duration;
use test_support::{TIMEOUT, eventually};

use crate::fakes::{Fixture, MAIN_RS, OTHER_ROOT, ROOT, fixture, stop_calls};

/// Nothing is trusted but `ROOT` when `trusted`.
fn fixture_trusting(trusted: bool) -> Fixture {
    let fixture = fixture();
    fixture.trusted.revoke("/");
    if trusted {
        fixture.trusted.trust(ROOT);
    }
    for program in [
        "rust-analyzer",
        "typescript-language-server",
        "yaml-language-server",
        "my-yaml-lsp",
    ] {
        fixture.locator.install(program);
    }
    fixture
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_server_that_runs_workspace_code_does_not_start_in_an_untrusted_folder() {
    let fixture = fixture_trusting(false);

    let view = fixture.open(ROOT, "rust", MAIN_RS);

    assert_eq!(
        view,
        json!({ "status": "untrusted", "languageId": "rust", "program": "rust-analyzer" })
    );
    assert!(fixture.launcher.started_servers().is_empty());
    assert!(fixture.live().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_same_folder_once_trusted_gets_its_server_and_only_that_folder() {
    let fixture = fixture_trusting(false);
    fixture.open(ROOT, "rust", MAIN_RS);

    fixture.trusted.trust(ROOT);

    assert_eq!(fixture.open(ROOT, "rust", MAIN_RS)["status"], "ready");
    assert_eq!(
        fixture.open(OTHER_ROOT, "rust", "/work/other/a.rs")["status"],
        "untrusted"
    );
    assert_eq!(fixture.launcher.started_servers().len(), 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_server_that_only_reads_starts_in_an_untrusted_folder() {
    let fixture = fixture_trusting(false);

    let view = fixture.open(ROOT, "yaml", "/work/repo/ci.yaml");

    assert_eq!(view["status"], "ready", "{view}");
}

struct CustomYaml;

impl LanguageServerPreferences for CustomYaml {
    fn stop_grace(&self) -> Option<Duration> {
        None
    }

    fn servers(&self) -> Vec<LanguageServerSpec> {
        vec![LanguageServerSpec::new(
            vec![LanguageId::new("yaml").expect("id")],
            "my-yaml-lsp",
            Vec::new(),
            "",
        )]
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_command_from_settings_needs_trust_whatever_the_language() {
    let mut fixture = fixture_trusting(false);
    fixture.handlers = fixture.handlers.with_preferences(Arc::new(CustomYaml));

    let view = fixture.open(ROOT, "yaml", "/work/repo/ci.yaml");

    assert_eq!(view["status"], "untrusted", "{view}");
    assert_eq!(view["program"], "my-yaml-lsp");
    assert!(fixture.launcher.started_servers().is_empty());
}

#[tokio::test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
async fn trust_taken_back_stops_the_servers_of_that_folder_that_need_it() {
    let fixture = fixture_trusting(true);
    fixture.trusted.trust(OTHER_ROOT);
    let revoked = fixture.ready(ROOT, "rust", MAIN_RS);
    let reading = fixture.ready(ROOT, "yaml", "/work/repo/ci.yaml");
    let elsewhere = fixture.ready(OTHER_ROOT, "rust", "/work/other/a.rs");
    let trust_changed = BroadcastEventBus::<ProjectTrustChanged>::default();
    fixture
        .handlers
        .follow_trust_changes(
            &trust_changed,
            &BroadcastEventBus::<ProjectOpened>::default(),
            &BroadcastEventBus::<ProjectClosed>::default(),
        )
        .expect("started on this runtime");

    fixture.trusted.revoke(ROOT);
    trust_changed.publish(ProjectTrustChanged {
        project_id: ProjectId::new(),
        trusted: false,
    });

    let (fixture, stopped) = tokio::task::spawn_blocking(move || {
        let stopped = eventually(TIMEOUT, || fixture.live() == [reading, elsewhere]);
        (fixture, stopped)
    })
    .await
    .expect("waited");
    assert!(stopped, "still live: {:?}", fixture.live());
    assert_eq!(fixture.launcher.calls(), stop_calls(revoked));
    assert_eq!(fixture.open(ROOT, "rust", MAIN_RS)["status"], "untrusted");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn trust_taken_back_while_a_server_starts_stops_it() {
    let fixture = fixture_trusting(true);

    let view = thread::scope(|scope| {
        let held = fixture.locator.hold("rust-analyzer");
        let opening = scope.spawn(|| fixture.open(ROOT, "rust", MAIN_RS));
        held.wait_entered(1);
        fixture.trusted.revoke(ROOT);
        assert_eq!(
            fixture
                .handlers
                .stop_untrusted_language_servers
                .handle(language::StopUntrustedLanguageServersCommand),
            0,
            "not registered yet"
        );
        held.release();
        opening.join().expect("opened")
    });

    assert_eq!(view["status"], "untrusted", "{view}");
    assert!(fixture.live().is_empty());
    for server in fixture.launcher.started_servers() {
        assert_eq!(fixture.launcher.sent_to(server.id()).len(), 2, "stopped");
    }
}
