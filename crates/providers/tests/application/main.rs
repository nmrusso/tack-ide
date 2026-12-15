//! Use cases of the Provider module against an in-memory fake of the `BinaryLocator` port.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod fakes;
mod launch_options_view;
mod list_provider_models;
mod list_providers;
mod plan_launch;
mod provider_kind_view;
