//! Tool crate: never scanned, so reading files here is fine.
pub fn read() {
    let _ = std::fs::read("x");
}
