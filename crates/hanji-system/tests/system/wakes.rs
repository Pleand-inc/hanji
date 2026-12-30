use std::time::Duration;

use hanji_system::Wakes;

use crate::waiting::{becomes_readable, is_readable_within};

const MORE_THAN_A_PAIR_HOLDS: usize = 100_000;

#[test]
fn a_loop_is_woken_until_it_took_every_wake() {
    let (mut woken, waker) = Wakes::pair().unwrap();
    let mut another = waker.another().unwrap();
    assert!(!woken.took_a_wake().unwrap());
    assert!(!is_readable_within(&woken, Duration::ZERO));
    for _ in 0..MORE_THAN_A_PAIR_HOLDS {
        another.wake().unwrap();
    }
    assert!(becomes_readable(&woken));
    assert!(woken.took_a_wake().unwrap());
    assert!(!is_readable_within(&woken, Duration::ZERO));
}

#[test]
fn a_loop_whose_waker_is_gone_is_woken() {
    let (mut woken, waker) = Wakes::pair().unwrap();
    drop(waker);
    assert!(becomes_readable(&woken));
    woken.drain().unwrap();
}
