//! A failure of a port keeps its cause: the I/O error is in the module error's `source()` chain
//! and in the message the command reports.

use std::error::Error;
use std::io;

use catalog::{
    CatalogCommandError, CatalogErrorKind, CatalogItemKind, CatalogSource, ListCatalogQuery,
    ReadCatalogItemQuery,
};

use crate::fakes::module;

const SKILL: &str = "/home/u/.claude/skills/review/SKILL.md";

/// The first I/O error in `error`'s cause chain (itself included).
fn io_cause<'a>(error: &'a (dyn Error + 'static)) -> Option<&'a io::Error> {
    std::iter::successors(Some(error), |error| (*error).source())
        .find_map(|error| error.downcast_ref::<io::Error>())
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_read_that_fails_with_an_io_error_keeps_it_as_its_cause() {
    let module = module();
    module.sources.add(
        None,
        CatalogItemKind::Skill,
        CatalogSource::User,
        SKILL,
        "review",
        "# Review\n",
    );
    module
        .handlers
        .list_catalog
        .handle(ListCatalogQuery { root: None })
        .expect("listed");
    module
        .sources
        .fail_read(SKILL, io::ErrorKind::PermissionDenied, "permission denied");

    let error = module
        .handlers
        .read_catalog_item
        .handle(ReadCatalogItemQuery {
            path: SKILL.to_owned(),
        })
        .expect_err("unreadable");

    let cause = io_cause(&error).expect("the I/O error is in the cause chain");
    assert_eq!(cause.kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(error.to_string(), format!("cannot read `{SKILL}`"));
    let reported = CatalogCommandError::from(error);
    assert_eq!(reported.kind, CatalogErrorKind::Io);
    assert_eq!(
        reported.message,
        format!("cannot read `{SKILL}`: permission denied")
    );
}
