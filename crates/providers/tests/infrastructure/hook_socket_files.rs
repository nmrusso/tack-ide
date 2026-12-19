//! What only the hook listener's Unix socket has: its file and folder modes, a stale socket left
//! by a dead app, a folder that is not the user's, the default path.

use std::fs;
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, PermissionsExt};
use std::os::unix::net::{UnixDatagram, UnixStream};
use std::path::PathBuf;

use providers::wiring::hook_socket_path;

use crate::hook_listener::start;
use crate::hook_support::{listening, socket_dir, socket_path};

fn mode(path: &std::path::Path) -> u32 {
    fs::metadata(path).expect("metadata").permissions().mode() & 0o777
}

fn nix_is_root() -> bool {
    nix::unistd::geteuid().is_root()
}

#[test]
fn the_socket_is_private_to_the_user() {
    let on = listening();
    let socket = on.listener.socket_path();

    assert!(
        fs::metadata(socket)
            .expect("socket")
            .file_type()
            .is_socket()
    );
    assert_eq!(mode(socket), 0o600);
    assert_eq!(mode(socket.parent().expect("dir")), 0o700);
}

#[test]
fn an_existing_directory_open_to_others_is_made_private() {
    let dir = socket_dir();
    let socket = socket_path(&dir);
    fs::DirBuilder::new()
        .mode(0o755)
        .create(socket.parent().expect("dir"))
        .expect("open dir");

    let _listener = start(socket.clone()).expect("listener");

    assert_eq!(mode(socket.parent().expect("dir")), 0o700);
}

#[test]
fn a_stale_socket_left_by_a_dead_app_is_replaced() {
    let dir = socket_dir();
    let socket = socket_path(&dir);
    fs::create_dir_all(socket.parent().expect("dir")).expect("dir");
    // A socket file nobody can connect to, as a dead app leaves it. Bound as a datagram socket
    // (never listening): a dropped stream listener could still accept for a moment while a
    // process another test forks holds a copy of its descriptor.
    drop(UnixDatagram::bind(&socket).expect("old socket"));
    assert!(socket.exists(), "the old socket file stays behind");
    assert!(
        UnixStream::connect(&socket).is_err(),
        "nobody answers on the old socket"
    );

    let listener = start(socket).expect("listener over a stale socket");

    UnixStream::connect(listener.socket_path()).expect("the new listener answers");
}

#[test]
fn a_file_that_is_not_a_socket_is_left_alone() {
    let dir = socket_dir();
    let socket = socket_path(&dir);
    fs::create_dir_all(socket.parent().expect("dir")).expect("dir");
    fs::write(&socket, "precious").expect("file");

    assert!(start(socket.clone()).is_err());
    assert_eq!(fs::read_to_string(&socket).expect("file"), "precious");
}

#[test]
fn a_directory_owned_by_someone_else_is_refused() {
    // `/` is owned by root: the listener must not put its socket in a directory it does not own.
    if nix_is_root() {
        return;
    }
    let result = start(PathBuf::from("/hooks.sock"));

    assert!(result.is_err());
}

#[test]
fn the_default_socket_is_under_the_runtime_dir_with_a_private_tmp_fallback() {
    assert_eq!(
        hook_socket_path(Some("/run/user/1000".as_ref())),
        PathBuf::from("/run/user/1000/tack-ide/hooks.sock")
    );
    let uid = nix::unistd::getuid();
    let fallback = PathBuf::from(format!("/tmp/tack-ide-{uid}/hooks.sock"));
    assert_eq!(hook_socket_path(None), fallback);
    assert_eq!(hook_socket_path(Some("".as_ref())), fallback);
    assert_eq!(hook_socket_path(Some("relative".as_ref())), fallback);
}
