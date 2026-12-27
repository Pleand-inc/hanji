use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use hanji_system::{Aside, Standing};

use crate::waiting::{becomes_readable, is_readable_within};

const TIME_TO_UNWIND: Duration = Duration::from_millis(50);

#[test]
fn the_source_is_read_when_the_outcome_is_there_and_not_before() {
    let (go_on, goes_on) = channel::<()>();
    let aside = Aside::begin("test", move || {
        goes_on.recv().unwrap();
        7
    })
    .unwrap();
    assert!(!is_readable_within(&aside, Duration::ZERO));
    assert!(matches!(aside.standing(), Standing::Working));
    go_on.send(()).unwrap();
    assert!(becomes_readable(&aside));
    assert!(matches!(aside.standing(), Standing::Done(7)));
}

#[test]
fn a_work_that_panics_is_lost() {
    let aside = Aside::<u8>::begin("test", || panic!("on purpose")).unwrap();
    assert!(becomes_readable(&aside));
    thread::sleep(TIME_TO_UNWIND);
    assert!(matches!(aside.standing(), Standing::Lost));
}
