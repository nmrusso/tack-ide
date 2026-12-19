//! `CodexModelCache` through `wiring` (the `ListProviderModels` query) on a temporary Codex home
//! holding a `models_cache.json` as Codex writes it. The real `~/.codex` is never read.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use providers::wiring::ProviderHandlers;
use providers::{ListProviderModelsQuery, ProviderKindView};
use serde_json::{Value, json};
use shared::FixedProcessEnvironment;
use test_support::{ScratchDir, scratch_dir};

struct CodexHome(ScratchDir);

impl CodexHome {
    fn new() -> Self {
        Self(scratch_dir())
    }

    fn cache(&self) -> PathBuf {
        self.0.path().join("models_cache.json")
    }

    fn with(content: impl AsRef<[u8]>) -> Self {
        let home = Self::new();
        fs::write(home.cache(), content).expect("cache written");
        home
    }

    /// `id=name` of each model offered for `provider` by the production module on this home.
    fn offered(&self, provider: ProviderKindView) -> Vec<String> {
        let environment = Arc::new(FixedProcessEnvironment::new(Vec::new()));
        ProviderHandlers::new(environment, Some(self.0.path().to_owned()), None)
            .list_provider_models
            .handle(ListProviderModelsQuery { provider })
            .into_iter()
            .map(|model| format!("{}={}", model.id, model.name))
            .collect()
    }

    fn codex(&self) -> Vec<String> {
        self.offered(ProviderKindView::Codex)
    }
}

fn entry(slug: &str, name: &str, visibility: &str, priority: i64) -> Value {
    json!({
        "slug": slug, "display_name": name, "visibility": visibility, "priority": priority,
        "description": "…", "supported_in_api": true, "upgrade": null,
    })
}

fn cache(models: &[Value]) -> String {
    json!({
        "fetched_at": "2026-01-02T03:04:05.678Z", "etag": "W/\"abc\"", "client_version": "0.169.0",
        "models": models,
    })
    .to_string()
}

#[test]
fn the_models_codex_lists_are_offered_by_priority_without_the_hidden_ones() {
    let home = CodexHome::with(cache(&[
        entry("second", "Second", "list", 2),
        entry("internal", "Internal", "hide", 0),
        entry("first", "First", "list", 1),
    ]));

    assert_eq!(home.codex(), ["first=First", "second=Second"]);
}

#[test]
fn codexs_list_is_not_claudes() {
    let home = CodexHome::with(cache(&[entry("first", "First", "list", 1)]));

    let claude = home.offered(ProviderKindView::Claude);

    assert!(claude.contains(&"opus=opus".to_owned()), "{claude:?}");
    assert!(!claude.contains(&"first=First".to_owned()), "{claude:?}");
}

#[test]
fn entries_that_are_no_models_are_skipped_and_odd_names_give_way_to_the_id() {
    let home = CodexHome::with(cache(&[
        json!("text"),
        json!({ "display_name": "No slug", "visibility": "list" }),
        json!({ "slug": 7, "visibility": "list" }),
        json!({ "slug": "no-visibility" }),
        entry(
            "--dangerously-bypass-approvals-and-sandbox",
            "Flag",
            "list",
            1,
        ),
        entry("two words", "Two words", "list", 1),
        entry("odd-name", "a\u{202e}b", "list", 1),
        json!({ "slug": "unnamed", "visibility": "list", "priority": "high" }),
    ]));

    assert_eq!(home.codex(), ["odd-name=odd-name", "unnamed=unnamed"]);
}

#[test]
fn a_file_that_is_missing_or_is_no_cache_means_no_models() {
    assert!(CodexHome::new().codex().is_empty(), "missing");
    let nested = "[".repeat(100_000);
    for content in ["", "{", "[]", "null", r#"{"models": {}}"#, &nested] {
        assert!(CodexHome::with(content).codex().is_empty());
    }
    assert!(CodexHome::with([0xff, 0xfe, 0x00]).codex().is_empty());
}

#[test]
fn a_huge_file_or_a_folder_is_not_read() {
    let huge = CodexHome::with(cache(&[entry("first", "First", "list", 1)]));
    // Opened to write, not only to append: Windows grows a file only with write access.
    let file = fs::OpenOptions::new()
        .write(true)
        .open(huge.cache())
        .expect("open");
    // Sparse: past the limit without writing it.
    file.set_len(5 * 1024 * 1024).expect("grown");
    drop(file);
    assert!(huge.codex().is_empty());

    let folder = CodexHome::new();
    fs::create_dir(folder.cache()).expect("folder");
    assert!(folder.codex().is_empty());
}

#[test]
#[cfg_attr(not(unix), ignore = "Unix only: a FIFO (`mkfifo`)")]
fn a_fifo_is_not_read() {
    // Without a writer, opening it to read would wait forever.
    let fifo = CodexHome::new();
    let made = Command::new("mkfifo").arg(fifo.cache()).status();
    assert!(made.expect("mkfifo runs").success());
    assert!(fifo.codex().is_empty());
}
