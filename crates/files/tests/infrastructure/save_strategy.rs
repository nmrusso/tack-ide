//! How a save writes an existing file, from who owns it and its links: whatever user runs the
//! tests.

use std::cell::Cell;

use files::wiring::{FileOwnership, SaveStrategy};

const ME: (u32, u32) = (1000, 1000);

fn owned_by(uid: u32, gid: u32, links: u64) -> FileOwnership {
    FileOwnership { uid, gid, links }
}

/// `SaveStrategy::choose` with a group change answering `settable`; also whether it was asked.
fn choose(file: FileOwnership, settable: bool) -> (SaveStrategy, bool) {
    let asked = Cell::new(false);
    let strategy = SaveStrategy::choose(file, ME, || {
        asked.set(true);
        settable
    });
    (strategy, asked.get())
}

#[test]
fn an_own_file_of_its_group_with_one_name_is_replaced() {
    assert_eq!(
        choose(owned_by(1000, 1000, 1), false),
        (SaveStrategy::Atomic, false)
    );
}

#[test]
fn an_own_file_of_another_group_of_its_owner_is_given_it_then_replaced() {
    assert_eq!(
        choose(owned_by(1000, 27, 1), true),
        (SaveStrategy::GroupThenAtomic, true)
    );
}

#[test]
fn an_own_file_of_a_group_its_owner_cannot_give_is_written_in_place() {
    assert_eq!(
        choose(owned_by(1000, 27, 1), false),
        (SaveStrategy::InPlace, true)
    );
}

#[test]
fn another_users_file_is_written_in_place() {
    assert_eq!(
        choose(owned_by(0, 1000, 1), true),
        (SaveStrategy::InPlace, false)
    );
}

#[test]
fn a_file_with_hard_links_is_written_in_place() {
    assert_eq!(
        choose(owned_by(1000, 27, 2), true),
        (SaveStrategy::InPlace, false)
    );
}
