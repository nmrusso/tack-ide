//! The gate itself: the real repository must satisfy every rule.

use std::path::Path;

use arch_tests::check_tree;

#[test]
fn the_repository_satisfies_every_architecture_rule() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let report = check_tree(&root);
    assert!(
        report.files_scanned() > 0,
        "no source files found under {}",
        root.display()
    );
    assert!(report.is_clean(), "\n{report}");
}
