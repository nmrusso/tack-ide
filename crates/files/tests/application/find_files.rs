use files::FindFilesQuery;

use crate::fakes::{ROOT, at, fixture};

fn find(query: &str, limit: u32) -> FindFilesQuery {
    FindFilesQuery {
        root: ROOT.to_owned(),
        query: query.to_owned(),
        limit,
        show_hidden: false,
        show_ignored: false,
    }
}

fn tree() -> crate::fakes::Fixture {
    let fixture = fixture();
    for dir in ["src", "src/ui", "src/domain", "target", ".github"] {
        fixture.fs.dir(&at(dir));
    }
    fixture.fs.file(&at("src/main.rs"), "");
    fixture.fs.file(&at("src/domain/main_rules.rs"), "");
    fixture.fs.file(&at("src/ui/view.tsx"), "");
    fixture.fs.file(&at("target/main.rs"), "");
    fixture.fs.ignore(&at("target"));
    fixture.fs.file(&at(".github/main.yml"), "");
    fixture
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn best_matches_come_first_with_their_relative_path() {
    let fixture = tree();

    let found = fixture
        .handlers
        .find_files
        .handle(find("main.rs", 0))
        .expect("found");

    let relative: Vec<&str> = found.iter().map(|f| f.relative_path.as_str()).collect();
    assert_eq!(relative, ["src/main.rs", "src/domain/main_rules.rs"]);
    assert_eq!(found[0].name, "main.rs");
    assert_eq!(found[0].path, at("src/main.rs"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn ignored_and_hidden_files_are_left_out_unless_asked() {
    let fixture = tree();
    let mut query = find("main", 0);

    let default = fixture
        .handlers
        .find_files
        .handle(query.clone())
        .expect("found");
    assert!(
        default
            .iter()
            .all(|f| !f.relative_path.starts_with("target"))
    );
    assert!(
        default
            .iter()
            .all(|f| !f.relative_path.starts_with(".github"))
    );

    query.show_hidden = true;
    query.show_ignored = true;
    let all = fixture.handlers.find_files.handle(query).expect("found");
    assert!(all.iter().any(|f| f.relative_path == "target/main.rs"));
    assert!(all.iter().any(|f| f.relative_path == ".github/main.yml"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn results_are_capped() {
    let fixture = tree();

    let found = fixture
        .handlers
        .find_files
        .handle(find("", 2))
        .expect("found");

    assert_eq!(found.len(), 2);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn no_match_is_an_empty_list() {
    let fixture = tree();

    let found = fixture
        .handlers
        .find_files
        .handle(find("zzz", 0))
        .expect("found");

    assert!(found.is_empty());
}
