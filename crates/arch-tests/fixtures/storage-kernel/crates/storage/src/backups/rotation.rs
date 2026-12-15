pub fn remove(path: &std::path::Path) {
    let _ = std::fs::remove_file(path);
    let _ = tokio::process::Command::new("sync");
}
