use language::ListLanguageServersQuery;
use test_support::abs;

use crate::fakes::{MAIN_RS, OTHER_ROOT, ROOT, fixture};

#[test]
fn lists_the_live_servers_oldest_first_with_their_documents() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    fixture.locator.install("vscode-json-language-server");
    let rust = fixture.ready(ROOT, "rust", MAIN_RS);
    let json = fixture.ready(OTHER_ROOT, "jsonc", "/work/other/tsconfig.json");

    let views = fixture
        .handlers
        .list_language_servers
        .handle(ListLanguageServersQuery);

    let summary: Vec<_> = views
        .into_iter()
        .map(|view| {
            (
                view.id,
                view.root,
                view.server,
                view.languages,
                view.documents,
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            (
                rust.to_string(),
                abs(ROOT),
                "rust-analyzer".to_owned(),
                vec!["rust".to_owned()],
                vec![abs(MAIN_RS)],
            ),
            (
                json.to_string(),
                abs(OTHER_ROOT),
                "vscode-json-language-server".to_owned(),
                vec!["json".to_owned(), "jsonc".to_owned()],
                vec![abs("/work/other/tsconfig.json")],
            ),
        ]
    );
}

#[test]
fn lists_nothing_before_any_server_starts() {
    assert!(fixture().live().is_empty());
}
