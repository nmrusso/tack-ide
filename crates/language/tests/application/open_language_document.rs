use std::path::Path;
use std::time::Duration;

use language::{LanguageError, LanguageServerLimits};
use serde_json::json;

use crate::fakes::{
    MAIN_RS, OTHER_ROOT, ROOT, fixture, fixture_with, open_command, server_id, stop_calls,
};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn starts_the_installed_server_for_the_document_and_registers_it() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");

    let view = fixture.open(ROOT, "rust", MAIN_RS);

    let started = fixture.launcher.started_servers();
    assert_eq!(started.len(), 1);
    let server = &started[0];
    assert_eq!(server.root().as_path(), Path::new(ROOT));
    assert_eq!(server.binary(), Path::new("/usr/bin/rust-analyzer"));
    assert_eq!(server.spec().program(), "rust-analyzer");
    assert_eq!(
        view,
        json!({
            "status": "ready",
            "started": true,
            "server": {
                "id": server.id().to_string(),
                "root": ROOT,
                "server": "rust-analyzer",
                "languages": ["rust"],
                "documents": [MAIN_RS],
            },
        })
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn starts_a_server_once_per_root_and_server() {
    let fixture = fixture();
    fixture.locator.install("typescript-language-server");

    let first = fixture.open(ROOT, "typescript", "/work/repo/a.ts");
    // A `.tsx` file in the same root shares the TypeScript server.
    let again = fixture.open(ROOT, "typescriptreact", "/work/repo/b.tsx");
    let other_root = fixture.open(OTHER_ROOT, "typescript", "/work/other/a.ts");

    assert_eq!(again["started"], false);
    assert_eq!(server_id(&again), server_id(&first));
    assert_eq!(
        again["server"]["documents"],
        json!(["/work/repo/a.ts", "/work/repo/b.tsx"])
    );
    assert_eq!(other_root["started"], true);
    assert_ne!(server_id(&other_root), server_id(&first));
    assert_eq!(fixture.launcher.started_servers().len(), 2);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn opening_the_same_document_twice_registers_it_once() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    fixture.open(ROOT, "rust", MAIN_RS);

    let again = fixture.open(ROOT, "rust", MAIN_RS);

    assert_eq!(again["server"]["documents"], json!([MAIN_RS]));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn reports_a_missing_server_with_its_install_command_and_starts_nothing() {
    let fixture = fixture();

    let view = fixture.open(ROOT, "python", "/work/repo/app.py");

    assert_eq!(
        view,
        json!({
            "status": "notInstalled",
            "languageId": "python",
            "program": "pyright-langserver",
            "installCommand": "npm install -g pyright",
        })
    );
    assert!(fixture.launcher.started_servers().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn reports_a_language_without_a_server() {
    let fixture = fixture();

    let view = fixture.open(ROOT, "cobol", "/work/repo/a.cbl");

    assert_eq!(
        view,
        json!({ "status": "unsupported", "languageId": "cobol" })
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn rejects_a_relative_root_or_document_or_an_invalid_language() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let open = |root: &str, language: &str, path: &str| {
        fixture
            .handlers
            .open_language_document
            .handle(open_command(root, language, path))
            .map(drop)
    };

    assert_eq!(
        open("repo", "rust", MAIN_RS),
        Err(LanguageError::RelativeRoot("repo".to_owned()))
    );
    assert_eq!(
        open(ROOT, "ru st", MAIN_RS),
        Err(LanguageError::InvalidLanguage("ru st".to_owned()))
    );
    assert_eq!(
        open(ROOT, "rust", "src/main.rs"),
        Err(LanguageError::RelativeDocument("src/main.rs".to_owned()))
    );
    assert!(fixture.launcher.started_servers().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_server_that_fails_to_start_is_not_kept() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    *fixture.launcher.fail_start.lock().expect("lock") =
        Some(LanguageError::Process("no such dir".to_owned()));

    let result = fixture
        .handlers
        .open_language_document
        .handle(open_command(ROOT, "rust", MAIN_RS));

    assert_eq!(
        result.map(drop),
        Err(LanguageError::Process("no such dir".to_owned()))
    );
    assert!(fixture.live().is_empty());
    // The next request tries again.
    assert_eq!(fixture.open(ROOT, "rust", MAIN_RS)["started"], true);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn stops_the_least_recently_used_server_to_stay_within_the_limit() {
    let fixture = fixture_with(LanguageServerLimits::new(Duration::from_secs(30), 2));
    fixture.locator.install("rust-analyzer");
    fixture.locator.install("bash-language-server");
    let oldest = fixture.ready("/a", "rust", "/a/main.rs");
    fixture.clock.advance(Duration::from_secs(1));
    let used_later = fixture.ready("/b", "rust", "/b/main.rs");
    fixture.clock.advance(Duration::from_secs(1));
    // Opening another document makes `/a` the most recently used.
    fixture.open("/a", "rust", "/a/lib.rs");
    fixture.clock.advance(Duration::from_secs(1));

    // Even with documents open, the cap wins: the least recently used one stops.
    let third = fixture.ready("/c", "shellscript", "/c/run.sh");

    assert_eq!(fixture.launcher.calls(), stop_calls(used_later));
    assert_eq!(fixture.live(), vec![oldest, third]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn closing_a_document_counts_as_using_the_server() {
    let fixture = fixture_with(LanguageServerLimits::new(Duration::from_secs(30), 2));
    fixture.locator.install("rust-analyzer");
    let first = fixture.ready("/a", "rust", "/a/main.rs");
    fixture.open("/a", "rust", "/a/lib.rs");
    fixture.clock.advance(Duration::from_secs(1));
    let second = fixture.ready("/b", "rust", "/b/main.rs");
    fixture.clock.advance(Duration::from_secs(1));
    fixture.close(first, "/a/lib.rs");
    fixture.clock.advance(Duration::from_secs(1));

    let third = fixture.ready("/c", "rust", "/c/main.rs");

    assert_eq!(fixture.launcher.calls(), stop_calls(second));
    assert_eq!(fixture.live(), vec![first, third]);
}
