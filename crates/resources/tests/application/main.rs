//! Use cases of the Resources module against in-memory fakes of its ports (`ProcessStats`,
//! `ResourceOwners`).

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::float_cmp,
    reason = "the asserted numbers are parsed or copied exactly, never computed"
)]

mod errors;
mod fakes;
mod resource_usage;
mod sampling;
mod watching;
