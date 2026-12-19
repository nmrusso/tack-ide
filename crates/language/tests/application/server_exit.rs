use crate::fakes::{ClientEvent, MAIN_RS, ROOT, fixture};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_server_that_exits_by_itself_is_reported_and_forgotten() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);
    let client = fixture.connect(id);

    fixture.launcher.server_exits(0, Some(101));

    assert_eq!(client.events(), vec![ClientEvent::Exited(Some(101))]);
    assert!(fixture.live().is_empty());
    assert_eq!(fixture.open(ROOT, "rust", MAIN_RS)["started"], true);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_server_killed_by_a_signal_exits_without_a_code() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);
    let client = fixture.connect(id);

    fixture.launcher.server_exits(0, None);

    assert_eq!(client.events(), vec![ClientEvent::Exited(None)]);
}
