use std::os::fd::AsFd;
use std::sync::mpsc::channel;

use hanji_holder::carrier::{Aside, Standing};
use rustix::event::{PollFd, PollFlags, Timespec, poll};

fn is_readable<Outcome: Send + 'static>(aside: &Aside<Outcome>, seconds: i64) -> bool {
    let wait = Timespec {
        tv_sec: seconds,
        tv_nsec: 0,
    };
    poll(
        &mut [PollFd::new(&aside.as_fd(), PollFlags::IN)],
        Some(&wait),
    )
    .unwrap()
        > 0
}

#[test]
fn the_descriptor_is_read_when_the_outcome_is_there_and_not_before() {
    let (go_on, goes_on) = channel::<()>();
    let aside = Aside::begin("test", move || {
        goes_on.recv().unwrap();
        7
    })
    .unwrap();
    assert!(!is_readable(&aside, 0));
    assert!(matches!(aside.standing(), Standing::Working));
    go_on.send(()).unwrap();
    assert!(is_readable(&aside, 20));
    assert!(matches!(aside.standing(), Standing::Done(7)));
}

#[test]
fn a_work_that_panics_is_lost() {
    let aside = Aside::<u8>::begin("test", || panic!("on purpose")).unwrap();
    assert!(is_readable(&aside, 20));
    crate::world::for_a_moment();
    assert!(matches!(aside.standing(), Standing::Lost));
}
