//! Allowed: a listed OS adapter file.
use std::fs::File;

pub struct InstanceLock {
    file: Option<File>,
}

impl InstanceLock {
    pub fn acquire() -> Self {
        Self { file: File::create("/nonexistent/lock").ok() }
    }
}
