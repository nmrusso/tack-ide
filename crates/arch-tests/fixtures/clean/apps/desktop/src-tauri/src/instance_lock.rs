//! A listed OS adapter of the composition root: it may reach the filesystem.
use std::fs::File;

pub struct InstanceLock {
    file: Option<File>,
}

impl InstanceLock {
    pub fn acquire() -> Self {
        Self { file: File::create("/nonexistent/lock").ok() }
    }
}
