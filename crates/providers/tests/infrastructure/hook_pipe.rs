//! What only the hook listener's named pipe has (Windows): a name of its own each time the app
//! starts. That only the user's account may open it is the pipe's security descriptor (one allow
//! entry, the user's SID), which a test running as that user cannot be refused by; the check of
//! the connecting process's user is `hook_listener`'s.

use std::path::Path;

use providers::wiring::default_hook_socket_path;

#[test]
fn the_app_listens_on_a_pipe_of_its_own_each_start() {
    let first = default_hook_socket_path();
    let second = default_hook_socket_path();

    for pipe in [&first, &second] {
        let name = pipe.to_str().expect("utf-8");
        assert!(name.starts_with(r"\\.\pipe\tack-ide-hooks-"), "{name}");
        assert!(Path::new(name).is_absolute(), "{name}");
    }
    assert_ne!(first, second);
}
