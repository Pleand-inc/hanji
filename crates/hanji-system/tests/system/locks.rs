use hanji_system::{Failure, Lock};

use crate::room::{Room, mode_of};

#[test]
fn a_lock_is_held_by_one_until_it_is_let_go() {
    let room = Room::for_the_test("lock");
    let place = room.at("lock");
    let held = Lock::take(&place).unwrap();
    assert_eq!(mode_of(&place), 0o600);
    assert!(matches!(Lock::take(&place), Err(Failure::HeldByAnother)));
    drop(held);
    Lock::take(&place).unwrap();
}
