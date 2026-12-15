// Offender: the kernel is held to domain purity because every domain depends on it.
pub fn load() -> Vec<u8> {
    std::fs::read("x").unwrap_or_default()
}
