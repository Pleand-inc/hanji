#![cfg(test)]

use crate::world::{data_in, frames_of, handles, pass, two_computers};
use hanji_channel::{Allowance, Channel, ChannelEvent, EndReason};
use std::collections::VecDeque;

const DAY: u64 = 86_400_000;

fn lives_until(ends: &mut (Channel, Channel), times: std::ops::Range<u64>) -> Vec<ChannelEvent> {
    let mut events = Vec::new();
    for now in times.step_by(500) {
        events.extend(ends.0.tick(now));
        events.extend(ends.1.tick(now));
        events.extend(pass(&mut ends.0, &mut ends.1, now));
        events.extend(pass(&mut ends.1, &mut ends.0, now));
    }
    events
}

#[test]
fn a_still_channel_stays_open_by_empty_frames() {
    let mut ends = two_computers().open(0);
    assert_eq!(lives_until(&mut ends, 0..600_000), []);
    assert!(!ends.0.is_over() && !ends.1.is_over());
}

#[test]
fn an_end_that_sent_nothing_for_fifteen_seconds_sends_an_empty_frame() {
    let (mut viewer, _) = two_computers().open(0);
    assert_eq!(viewer.acts_next_at(Allowance::EveryFrame), Some(15_000));
    assert_eq!(frames_of(&mut viewer, 14_999).len(), 0);
    assert_eq!(frames_of(&mut viewer, 15_000).len(), 1);
    assert_eq!(frames_of(&mut viewer, 15_001).len(), 0);
}

#[test]
fn an_end_that_hears_nothing_for_forty_five_seconds_treats_the_channel_as_cut() {
    let (mut viewer, mut holder) = two_computers().open(0);
    holder.write(b"output");
    let events = pass(&mut holder, &mut viewer, 10_000);
    handles(&mut viewer, &events, 10_000);
    assert_eq!(viewer.tick(54_999), []);
    assert_eq!(viewer.tick(55_000), [ChannelEvent::Cut]);
    assert!(viewer.is_over());
}

#[test]
fn a_frame_that_is_not_acknowledged_for_forty_five_seconds_is_a_cut_while_others_arrive() {
    let (mut viewer, mut holder) = two_computers().open(0);
    let mut late = VecDeque::new();
    let mut cut_at = None;
    for now in (0..100_000).step_by(1_000) {
        holder.write(b"clock");
        late.extend(
            frames_of(&mut holder, now)
                .into_iter()
                .map(|frame| (now + 40_000, frame)),
        );
        viewer.write(b"key");
        frames_of(&mut viewer, now);
        while late.front().is_some_and(|(at, _)| *at <= now) {
            let (_, frame) = late.pop_front().unwrap();
            viewer.receive(&frame, now);
        }
        if viewer.tick(now) == [ChannelEvent::Cut] {
            cut_at = Some(now);
            break;
        }
    }
    assert_eq!(cut_at, Some(45_000));
}

#[test]
fn the_asking_end_opens_the_next_channel_a_minute_before_the_day_ends() {
    let mut ends = two_computers().open(0);
    let minute_before = DAY - 60_000;
    assert_eq!(lives_until(&mut ends, 0..minute_before), []);
    assert_eq!(
        lives_until(&mut ends, minute_before..DAY),
        [ChannelEvent::OpenTheNext]
    );
    assert_eq!(ends.0.tick(DAY), [ChannelEvent::Ended(EndReason::Age)]);
    assert_eq!(ends.1.tick(DAY), [ChannelEvent::Ended(EndReason::Age)]);
}

#[test]
fn no_key_of_a_day_old_channel_reads_a_frame_of_the_next_one() {
    let computers = two_computers();
    let now = DAY - 60_000;
    let (mut old_viewer, mut old_holder) = computers.open(0);
    let (mut new_viewer, mut new_holder) = computers.open(now);
    let refused = [ChannelEvent::Ended(EndReason::FrameNotAuthentic)];

    new_viewer.write(b"from the viewer");
    let frame = frames_of(&mut new_viewer, now).remove(0);
    assert_eq!(old_holder.receive(&frame, now), refused);
    assert_eq!(
        data_in(&new_holder.receive(&frame, now)),
        b"from the viewer"
    );

    new_holder.write(b"from the holder");
    let frame = frames_of(&mut new_holder, now).remove(0);
    assert_eq!(old_viewer.receive(&frame, now), refused);
    assert_eq!(
        data_in(&new_viewer.receive(&frame, now)),
        b"from the holder"
    );
}

#[test]
fn what_is_typed_while_a_channel_gives_way_to_the_next_is_read_once_and_in_order() {
    let computers = two_computers();
    let (mut old_viewer, mut old_holder) = computers.open(0);
    let (mut new_viewer, mut new_holder) = computers.open(0);
    old_viewer.write(b"echo ");
    old_viewer.end(EndReason::HandedOver);
    new_viewer.write(b"hello");
    let mut read = pass(&mut old_viewer, &mut old_holder, 0);
    assert_eq!(read.pop(), Some(ChannelEvent::Ended(EndReason::HandedOver)));
    read.extend(pass(&mut new_viewer, &mut new_holder, 0));
    assert_eq!(data_in(&read), b"echo hello");
}
