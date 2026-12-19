//! The `gh` adapter against a fake `gh` (`test_support`'s fake program) answering recorded
//! JSON. Never the real GitHub.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::panic,
    reason = "test helpers outside `#[test]` fns fail loudly on unexpected shapes"
)]

mod gh_code_host;
mod support;
