//! Use cases of the Catalog module against in-memory fakes of its ports.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod errors;
mod fakes;
mod list_catalog;
mod read_catalog_item;
mod watch_catalog;
