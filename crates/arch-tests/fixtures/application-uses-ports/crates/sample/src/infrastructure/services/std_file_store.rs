// Allowed: infrastructure implements the port with the real filesystem.
use std::fs;

use crate::application::ports::file_store::FileStore;

pub struct StdFileStore;

impl FileStore for StdFileStore {
    fn read(&self, path: &str) -> Option<String> {
        fs::read_to_string(path).ok()
    }
}
