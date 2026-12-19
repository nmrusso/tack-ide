use language::ListLanguageServersQuery;

use crate::fakes::{MAIN_RS, OTHER_ROOT, ROOT, fixture};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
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
                ROOT.to_owned(),
                "rust-analyzer".to_owned(),
                vec!["rust".to_owned()],
                vec![MAIN_RS.to_owned()],
            ),
            (
                json.to_string(),
                OTHER_ROOT.to_owned(),
                "vscode-json-language-server".to_owned(),
                vec!["json".to_owned(), "jsonc".to_owned()],
                vec!["/work/other/tsconfig.json".to_owned()],
            ),
        ]
    );
}

#[test]
fn lists_nothing_before_any_server_starts() {
    assert!(fixture().live().is_empty());
}
