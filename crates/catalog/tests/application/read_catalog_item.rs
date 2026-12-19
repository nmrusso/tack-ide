use catalog::{
    CatalogCommandError, CatalogErrorKind, CatalogItemKind, CatalogSource, FrontmatterEntryView,
    ListCatalogQuery, ReadCatalogItemQuery,
};

use crate::fakes::{Module, module};

const SKILL: &str = "/home/u/.claude/skills/review/SKILL.md";

fn listed() -> Module {
    let module = module();
    module.sources.add(
        None,
        CatalogItemKind::Skill,
        CatalogSource::User,
        SKILL,
        "review",
        "---\nname: review\nallowed-tools: Read, Grep\n---\n# Review\n\nSteps.\n",
    );
    module
        .handlers
        .list_catalog
        .handle(ListCatalogQuery { root: None })
        .expect("listed");
    module
}

fn read(path: &str) -> ReadCatalogItemQuery {
    ReadCatalogItemQuery {
        path: path.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_listed_item_is_read_as_frontmatter_and_body() {
    let module = listed();
    let document = module
        .handlers
        .read_catalog_item
        .handle(read(SKILL))
        .expect("read");
    assert_eq!(document.path, SKILL);
    assert_eq!(
        document.frontmatter,
        vec![
            FrontmatterEntryView {
                key: "name".to_owned(),
                value: "review".to_owned()
            },
            FrontmatterEntryView {
                key: "allowed-tools".to_owned(),
                value: "Read, Grep".to_owned()
            },
        ]
    );
    assert_eq!(document.body, "# Review\n\nSteps.\n");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_current_text_is_read() {
    let module = listed();
    module.sources.set_text(SKILL, "edited\n");
    let document = module
        .handlers
        .read_catalog_item
        .handle(read(SKILL))
        .expect("read");
    assert!(document.frontmatter.is_empty());
    assert_eq!(document.body, "edited\n");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn only_listed_paths_can_be_read() {
    let module = listed();
    module.sources.set_text("/etc/secret.md", "no");
    let error = module
        .handlers
        .read_catalog_item
        .handle(read("/etc/secret.md"))
        .expect_err("not listed");
    assert_eq!(
        CatalogCommandError::from(error).kind,
        CatalogErrorKind::NotListed
    );
    let error = module
        .handlers
        .read_catalog_item
        .handle(read("relative/SKILL.md"))
        .expect_err("relative");
    assert_eq!(
        CatalogCommandError::from(error).kind,
        CatalogErrorKind::InvalidInput
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_listed_item_deleted_since_is_not_found() {
    let module = listed();
    module.sources.remove_text(SKILL);
    let error = module
        .handlers
        .read_catalog_item
        .handle(read(SKILL))
        .expect_err("gone");
    assert_eq!(
        CatalogCommandError::from(error).kind,
        CatalogErrorKind::NotFound
    );
}
