use std::time::Duration;

use crate::fakes::{GRACE, MAIN_RS, OTHER_ROOT, ROOT, fixture, stop_calls};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_server_with_open_documents_never_stops_for_inactivity() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);

    fixture.clock.advance(Duration::from_secs(24 * 3600));

    assert_eq!(fixture.stop_unused(), 0);
    assert_eq!(fixture.live(), vec![id]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn stops_only_the_servers_whose_grace_ran_out() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let early = fixture.ready(ROOT, "rust", MAIN_RS);
    let late = fixture.ready(OTHER_ROOT, "rust", "/work/other/main.rs");
    fixture.close(early, MAIN_RS);
    fixture.clock.advance(Duration::from_secs(10));
    fixture.close(late, "/work/other/main.rs");
    fixture
        .clock
        .advance(GRACE.checked_sub(Duration::from_secs(10)).unwrap());

    assert_eq!(fixture.stop_unused(), 1);
    assert_eq!(fixture.launcher.calls(), stop_calls(early));
    assert_eq!(fixture.live(), vec![late]);
}
