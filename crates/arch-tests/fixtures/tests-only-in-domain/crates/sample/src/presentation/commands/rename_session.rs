use crate::wiring::Handlers;

pub fn rename_session(handlers: &Handlers) {
    let _ = handlers;
}

/// Allowed: a `test-support` feature gate compiles doubles for other crates' tests; it is not an
/// inline test.
#[cfg(any(test, feature = "test-support"))]
pub fn in_memory() {}
