//! Breaks the rule: OS I/O outside the listed adapter files.
pub fn save(text: &str) {
    let _ = std::fs::write(std::env::temp_dir().join("cache"), text);
}
