use std::path::PathBuf;
use std::sync::Arc;

use catalog::{
    CatalogChanged, CatalogCommandError, CatalogErrorKind, CatalogItemKind, CatalogScope,
    CatalogSource, ListCatalogQuery, ReadCatalogItemQuery, UnwatchAllCatalogsCommand,
    UnwatchCatalogCommand, WatchCatalogCommand, WatchTarget,
};

use crate::fakes::{FixedRoots, module};

const ROOT: &str = "/code/app";

fn watch(root: Option<&str>) -> WatchCatalogCommand {
    WatchCatalogCommand {
        root: root.map(str::to_owned),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn watching_a_root_follows_the_users_folders_and_the_roots_own() {
    let module = module();
    module
        .handlers
        .watch_catalog
        .handle(watch(Some(ROOT)))
        .expect("watching");
    assert_eq!(
        module.watcher.scopes(),
        vec![
            CatalogScope::User,
            CatalogScope::Project(PathBuf::from(ROOT))
        ]
    );
    let watched = module.watcher.watched.lock().expect("lock");
    assert_eq!(
        watched[&CatalogScope::Project(PathBuf::from(ROOT))].0,
        vec![WatchTarget::new("/code/app/.claude", &["skills"])]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn changes_are_published_with_their_root() {
    let mut module = module();
    module
        .handlers
        .watch_catalog
        .handle(watch(Some(ROOT)))
        .expect("watching");

    module
        .watcher
        .fire(&CatalogScope::Project(PathBuf::from(ROOT)));
    module.watcher.fire(&CatalogScope::User);

    assert_eq!(
        module.changes.try_recv().expect("open"),
        Some(CatalogChanged {
            root: Some(PathBuf::from(ROOT))
        })
    );
    assert_eq!(
        module.changes.try_recv().expect("open"),
        Some(CatalogChanged { root: None })
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn unwatching_a_root_keeps_the_users_folders() {
    let module = module();
    module
        .handlers
        .watch_catalog
        .handle(watch(Some(ROOT)))
        .expect("watching");
    module
        .handlers
        .unwatch_catalog
        .handle(UnwatchCatalogCommand {
            root: ROOT.to_owned(),
        })
        .expect("unwatched");
    assert_eq!(module.watcher.scopes(), vec![CatalogScope::User]);
    assert_eq!(
        module
            .handlers
            .unwatch_all_catalogs
            .handle(UnwatchAllCatalogsCommand),
        1
    );
    assert!(module.watcher.scopes().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_unknown_root_is_not_watched() {
    let module = module();
    module
        .handlers
        .restrict_roots_to(Arc::new(FixedRoots(vec![ROOT.into()])));
    let error = module
        .handlers
        .watch_catalog
        .handle(watch(Some("/elsewhere")))
        .expect_err("unknown");
    assert_eq!(
        CatalogCommandError::from(error).kind,
        CatalogErrorKind::UnknownRoot
    );
    assert!(module.watcher.scopes().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn unwatching_a_root_forgets_what_its_listing_returned() {
    const PROJECT_SKILL: &str = "/code/app/.claude/skills/ship/SKILL.md";
    let module = module();
    module.sources.add(
        Some(ROOT),
        CatalogItemKind::Skill,
        CatalogSource::Project,
        PROJECT_SKILL,
        "ship",
        "# Ship\n",
    );
    module
        .handlers
        .list_catalog
        .handle(ListCatalogQuery {
            root: Some(ROOT.to_owned()),
        })
        .expect("listed");
    let read = || {
        module
            .handlers
            .read_catalog_item
            .handle(ReadCatalogItemQuery {
                path: PROJECT_SKILL.to_owned(),
            })
    };
    read().expect("listed, so readable");

    module
        .handlers
        .unwatch_catalog
        .handle(UnwatchCatalogCommand {
            root: ROOT.to_owned(),
        })
        .expect("unwatched");

    let error = read().expect_err("no longer listed");
    assert_eq!(
        CatalogCommandError::from(error).kind,
        CatalogErrorKind::NotListed
    );
}
