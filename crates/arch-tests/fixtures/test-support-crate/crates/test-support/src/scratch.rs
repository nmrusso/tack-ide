use std::fs;
use std::path::PathBuf;

pub fn scratch_dir() -> PathBuf {
    let dir = std::env::temp_dir().join("fixture");
    fs::create_dir_all(&dir).ok();
    dir
}
