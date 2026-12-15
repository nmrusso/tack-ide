// Offender: the environment and the filesystem, grouped and renamed.
use std::{env, fs::read_to_string as read};

pub fn read_config() -> String {
    let _ = env::var("HOME");
    read("config").unwrap_or_default()
}
