//! Unix semantics for tests that need them (modes, owners, inodes, byte names, Unix sockets),
//! under the names `std::os::unix` gives them, so a test compiles on every platform.
//!
//! On Unix they are `std`'s own. Elsewhere the ones Windows has no equivalent for panic: a test
//! that relies on them is ignored there by name (`#[cfg_attr(not(unix), ignore = "..")]`), never
//! passed silently. `symlink` makes a real link on Windows too (Developer Mode or an
//! administrator is needed to create one).

#[cfg(unix)]
pub use std::os::unix::ffi::OsStrExt;
#[cfg(unix)]
pub use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt, symlink};
#[cfg(unix)]
pub use std::os::unix::net::UnixStream;

#[cfg(not(unix))]
pub use windows::{DirBuilderExt, MetadataExt, OsStrExt, PermissionsExt, UnixStream, symlink};

/// The process group of `pid`; `None` when it is gone.
#[cfg(unix)]
pub fn process_group(pid: u32) -> Option<u32> {
    let pid = nix::unistd::Pid::from_raw(i32::try_from(pid).ok()?);
    u32::try_from(nix::unistd::getpgid(Some(pid)).ok()?.as_raw()).ok()
}

/// The process session of `pid` (its leader's pid); `None` when it is gone.
#[cfg(unix)]
pub fn process_session(pid: u32) -> Option<u32> {
    let pid = nix::unistd::Pid::from_raw(i32::try_from(pid).ok()?);
    u32::try_from(nix::unistd::getsid(Some(pid)).ok()?.as_raw()).ok()
}

/// The CPU time (user + system) the kernel counted for this process so far, in seconds.
#[cfg(unix)]
pub fn own_cpu_secs() -> f64 {
    use nix::sys::resource::{UsageWho, getrusage};
    let usage = getrusage(UsageWho::RUSAGE_SELF).expect("getrusage");
    let secs = |time: nix::sys::time::TimeVal| {
        let (seconds, micros) = (time.tv_sec(), time.tv_usec());
        seconds as f64 + micros as f64 / 1e6
    };
    secs(usage.user_time()) + secs(usage.system_time())
}

#[cfg(not(unix))]
pub fn process_group(_pid: u32) -> Option<u32> {
    panic!("process groups are Unix only: ignore this test on Windows")
}

#[cfg(not(unix))]
pub fn process_session(_pid: u32) -> Option<u32> {
    panic!("process sessions are Unix only: ignore this test on Windows")
}

#[cfg(not(unix))]
pub fn own_cpu_secs() -> f64 {
    panic!("`getrusage` is Unix only: ignore this test on Windows")
}

#[cfg(not(unix))]
mod windows {
    use std::ffi::OsStr;
    use std::fs::{DirBuilder, Metadata, Permissions};
    use std::io::{self, Read, Write};
    use std::path::Path;

    fn unix_only(what: &str) -> ! {
        panic!("{what} is Unix only: ignore this test on Windows")
    }

    /// A link at `link` to `original` (a folder link when `original`, read from the link's
    /// folder, is a folder).
    pub fn symlink(original: impl AsRef<Path>, link: impl AsRef<Path>) -> io::Result<()> {
        let (original, link) = (original.as_ref(), link.as_ref());
        let target = link
            .parent()
            .map_or_else(|| original.to_path_buf(), |folder| folder.join(original));
        if target.is_dir() {
            std::os::windows::fs::symlink_dir(original, link)
        } else {
            std::os::windows::fs::symlink_file(original, link)
        }
    }

    pub trait PermissionsExt {
        fn mode(&self) -> u32;
        fn set_mode(&mut self, mode: u32);
        fn from_mode(mode: u32) -> Self;
    }

    impl PermissionsExt for Permissions {
        fn mode(&self) -> u32 {
            unix_only("a file mode")
        }

        fn set_mode(&mut self, _mode: u32) {
            unix_only("a file mode")
        }

        fn from_mode(_mode: u32) -> Self {
            unix_only("a file mode")
        }
    }

    pub trait MetadataExt {
        fn dev(&self) -> u64;
        fn ino(&self) -> u64;
        fn mode(&self) -> u32;
        fn nlink(&self) -> u64;
        fn uid(&self) -> u32;
        fn gid(&self) -> u32;
    }

    impl MetadataExt for Metadata {
        fn dev(&self) -> u64 {
            unix_only("a device number")
        }

        fn ino(&self) -> u64 {
            unix_only("an inode")
        }

        fn mode(&self) -> u32 {
            unix_only("a file mode")
        }

        fn nlink(&self) -> u64 {
            unix_only("a hard link count")
        }

        fn uid(&self) -> u32 {
            unix_only("a file's owner")
        }

        fn gid(&self) -> u32 {
            unix_only("a file's group")
        }
    }

    pub trait DirBuilderExt {
        fn mode(&mut self, mode: u32) -> &mut Self;
    }

    impl DirBuilderExt for DirBuilder {
        fn mode(&mut self, _mode: u32) -> &mut Self {
            unix_only("a folder mode")
        }
    }

    pub trait OsStrExt {
        fn from_bytes(bytes: &[u8]) -> &Self;
        fn as_bytes(&self) -> &[u8];
    }

    impl OsStrExt for OsStr {
        /// UTF-8 bytes only: Windows names are not bytes.
        fn from_bytes(bytes: &[u8]) -> &Self {
            Self::new(std::str::from_utf8(bytes).unwrap_or_else(|_| unix_only("a name of bytes")))
        }

        fn as_bytes(&self) -> &[u8] {
            self.to_str()
                .unwrap_or_else(|| unix_only("a name of bytes"))
                .as_bytes()
        }
    }

    /// A connection to a Unix socket, which Windows does not offer to `std`: it never connects.
    pub struct UnixStream(std::convert::Infallible);

    impl UnixStream {
        /// # Errors
        ///
        /// Always `Unsupported`.
        pub fn connect(_path: impl AsRef<Path>) -> io::Result<Self> {
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Unix sockets are Unix only: ignore this test on Windows",
            ))
        }
    }

    impl Read for UnixStream {
        fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
            match self.0 {}
        }
    }

    impl Write for UnixStream {
        fn write(&mut self, _buffer: &[u8]) -> io::Result<usize> {
            match self.0 {}
        }

        fn flush(&mut self) -> io::Result<()> {
            match self.0 {}
        }
    }
}
