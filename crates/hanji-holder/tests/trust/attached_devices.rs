#![cfg(test)]

use std::time::{Duration, Instant};

use hanji_channel::EndReason;

use crate::device::Device;
use crate::kept_channel::{
    acknowledges_everything, are_attached_now, is_answered, waits_for_the_attached,
};
use crate::visited::Visited;

const SHARE_OF_THE_HOLDER_OF_A_SECOND: Duration = Duration::from_millis(500);
const LESS_THAN_A_SILENCE: Duration = Duration::from_secs(40);
const TIMES_OF_AN_HOUR: usize = 90;

#[test]
fn an_app_is_told_of_a_device_within_half_a_second_after_its_channel_opened() {
    let laptop = Device::named("집 맥북", 180);
    let mut visited = Visited::by_the_personal_group_of("named-at-once", &[&laptop]);
    visited.is_asked_by(&laptop).opened();
    let opened = Instant::now();
    waits_for_the_attached(&mut visited.app, &[&laptop]);
    assert!(opened.elapsed() < SHARE_OF_THE_HOLDER_OF_A_SECOND);
}

#[test]
fn a_device_counts_as_attached_after_an_hour_and_no_longer_half_a_second_after_its_end() {
    let laptop = Device::named("집 맥북", 181);
    let mut visited = Visited::by_the_personal_group_of("an-hour", &[&laptop]);
    let mut visit = visited.is_asked_by(&laptop).opened();
    visit.is_greeted(&mut visited.relay);
    for _ in 0..TIMES_OF_AN_HOUR {
        is_answered(&mut visit, &mut visited.relay);
        acknowledges_everything(&mut visit, &visited.relay);
        visited.world.time_passes(LESS_THAN_A_SILENCE);
    }
    is_answered(&mut visit, &mut visited.relay);
    are_attached_now(&mut visited.app, &[&laptop]);
    visit.channel.end(EndReason::WindowLeft);
    visit.sends(&visited.relay);
    let ended = Instant::now();
    waits_for_the_attached(&mut visited.app, &[]);
    assert!(ended.elapsed() < SHARE_OF_THE_HOLDER_OF_A_SECOND);
}

#[test]
fn a_device_that_is_silent_for_45_seconds_is_attached_no_longer_while_another_one_talks() {
    let (laptop, tablet) = (Device::named("집 맥북", 182), Device::named("둘째 맥", 183));
    let mut visited = Visited::by_the_personal_group_of("silent-device", &[&laptop, &tablet]);
    let mut silent = visited.is_asked_by(&laptop).opened();
    let mut talking = visited.is_asked_by(&tablet).opened();
    for visit in [&mut silent, &mut talking] {
        visit.is_greeted(&mut visited.relay);
        is_answered(visit, &mut visited.relay);
        acknowledges_everything(visit, &visited.relay);
    }
    for seconds in [20, 20] {
        visited.world.time_passes(Duration::from_secs(seconds));
        is_answered(&mut talking, &mut visited.relay);
        acknowledges_everything(&mut talking, &visited.relay);
    }
    are_attached_now(&mut visited.app, &[&laptop, &tablet]);
    visited.world.time_passes(Duration::from_secs(6));
    waits_for_the_attached(&mut visited.app, &[&tablet]);
    is_answered(&mut talking, &mut visited.relay);
}
