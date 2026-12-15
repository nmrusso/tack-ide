//! Application tests of the Runs module, with in-memory fakes of its ports.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::float_cmp,
    reason = "the asserted numbers are parsed or copied exactly, never computed"
)]

mod annotations;
mod configurations;
mod detection;
mod errors;
mod fakes;
mod previews;
mod restart_race;
mod run_outputs;
mod runs;
