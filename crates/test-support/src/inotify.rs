use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// How many inotify watches of this process (any instance) are on `folder` itself: the kernel's
/// own count, as `/proc/self/fdinfo` lists them. Other tests' folders have other inodes, so
/// tests running alongside do not count.
///
/// Linux only: elsewhere it panics, so a test that counts watches is ignored there by name
/// (`#[cfg_attr(not(target_os = "linux"), ignore = "..")]`), never passed silently.
pub fn inotify_watches_on(folder: &Path) -> usize {
    watches_on(&[folder.to_path_buf()])
}

/// Like `inotify_watches_on`, on `folder` and every folder under it (symlinks not followed).
pub fn inotify_watches_in(folder: &Path) -> usize {
    let mut folders = vec![folder.to_path_buf()];
    let mut next = 0;
    while let Some(folder) = folders.get(next).cloned() {
        next += 1;
        let children = fs::read_dir(&folder).expect("readable folder");
        folders.extend(
            children
                .filter_map(Result::ok)
                .filter(|child| child.file_type().is_ok_and(|kind| kind.is_dir()))
                .map(|child| child.path()),
        );
    }
    watches_on(&folders)
}

fn watches_on(folders: &[PathBuf]) -> usize {
    let watches = watches_by_inode();
    folders
        .iter()
        .map(|folder| inode(folder))
        .map(|inode| watches.get(&inode).copied().unwrap_or(0))
        .sum()
}

#[cfg(unix)]
fn inode(folder: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt;
    fs::metadata(folder).expect("folder").ino()
}

#[cfg(not(unix))]
fn inode(_folder: &Path) -> u64 {
    panic!("inotify watches are counted on Linux only: ignore this test elsewhere")
}

/// Lines `inotify wd:<hex> ino:<hex> sdev:…` of every inotify descriptor of the process.
#[cfg(target_os = "linux")]
fn watches_by_inode() -> HashMap<u64, usize> {
    let mut watches = HashMap::new();
    let descriptors = fs::read_dir("/proc/self/fdinfo").expect("procfs");
    for descriptor in descriptors.filter_map(Result::ok) {
        // Closed meanwhile by a test running alongside.
        let Ok(info) = fs::read_to_string(descriptor.path()) else {
            continue;
        };
        for line in info.lines().filter(|line| line.starts_with("inotify wd:")) {
            let inode = line
                .split_whitespace()
                .find_map(|field| field.strip_prefix("ino:"))
                .and_then(|inode| u64::from_str_radix(inode, 16).ok());
            if let Some(inode) = inode {
                *watches.entry(inode).or_default() += 1;
            }
        }
    }
    watches
}

#[cfg(not(target_os = "linux"))]
fn watches_by_inode() -> HashMap<u64, usize> {
    panic!("inotify watches are counted on Linux only: ignore this test elsewhere")
}
