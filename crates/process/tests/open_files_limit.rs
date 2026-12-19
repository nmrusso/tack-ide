//! `raise_open_files_limit` against the real process limits. A test binary of its own: it
//! changes the limit of the whole process.

use process::raise_open_files_limit;
#[cfg(unix)]
use rustix::process::{Resource, getrlimit};

#[cfg(target_os = "macos")]
#[test]
fn the_limit_of_an_app_opened_from_finder_is_raised_up_to_open_max() {
    use rustix::process::{Rlimit, setrlimit};

    // What launchd gives an app opened from Finder.
    let hard = getrlimit(Resource::Nofile).maximum;
    setrlimit(
        Resource::Nofile,
        Rlimit {
            current: Some(256),
            maximum: hard,
        },
    )
    .expect("lowered");

    let raised = raise_open_files_limit();

    let wanted = hard.map_or(10_240, |hard| hard.min(10_240));
    assert_eq!(raised, Some(wanted));
    assert_eq!(getrlimit(Resource::Nofile).current, Some(wanted));
    assert_eq!(
        getrlimit(Resource::Nofile).maximum,
        hard,
        "the hard limit is kept"
    );
    // Never lowered.
    assert_eq!(raise_open_files_limit(), Some(wanted));
}

#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn elsewhere_the_limit_is_left_alone() {
    let before = getrlimit(Resource::Nofile);

    assert_eq!(raise_open_files_limit(), None);

    let after = getrlimit(Resource::Nofile);
    assert_eq!(
        (after.current, after.maximum),
        (before.current, before.maximum)
    );
}

#[cfg(not(unix))]
#[test]
fn windows_has_no_limit_to_raise() {
    assert_eq!(raise_open_files_limit(), None);
}
