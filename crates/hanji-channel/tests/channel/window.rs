#![cfg(test)]

use crate::world::{data_in, frames_of, handles, pass, two_computers};
use hanji_channel::{Channel, ChannelEvent, EndReason, MOST_BYTES_ON_THE_WAY};
use std::collections::VecDeque;
use std::ops::RangeInclusive;

const STEP: u64 = 100;
const BYTES_IN_A_STEP: usize = 1_024;

struct SlowReader {
    waiting: VecDeque<u8>,
    read: Vec<u8>,
}

impl SlowReader {
    fn takes(&mut self, channel: &mut Channel, now: u64) {
        let count = self.waiting.len().min(BYTES_IN_A_STEP);
        self.read.extend(self.waiting.drain(..count));
        channel.handled(count, now);
    }
}

#[test]
fn a_long_paste_to_a_slow_reader_stays_within_the_bound_and_arrives_whole() {
    let (mut viewer, mut holder) = two_computers().open(0);
    let paste = (0..=250_u8).cycle().take(1_000_000).collect::<Vec<_>>();
    viewer.write(&paste);
    let mut reader = SlowReader {
        waiting: VecDeque::new(),
        read: Vec::new(),
    };
    let mut now = 0;
    while reader.read.len() < paste.len() {
        for frame in frames_of(&mut viewer, now) {
            reader.waiting.extend(data_in(&holder.receive(&frame, now)));
        }
        assert!(reader.waiting.len() <= MOST_BYTES_ON_THE_WAY, "at {now}");
        reader.takes(&mut holder, now);
        pass(&mut holder, &mut viewer, now);
        now += STEP;
        assert!(viewer.tick(now).is_empty() && holder.tick(now).is_empty());
        assert!(now < 200_000, "the paste does not go on");
    }
    assert_eq!(reader.read, paste);
}

fn frames_during(channel: &mut Channel, times: RangeInclusive<u64>) -> Vec<Vec<u8>> {
    times
        .step_by(50)
        .flat_map(|now| frames_of(channel, now))
        .collect()
}

#[test]
fn output_statements_and_empty_frames_count_together_until_the_viewer_acknowledges() {
    let computers = two_computers();
    let statements = computers.record.to_give();
    for statements_come_first in [true, false] {
        let (mut viewer, mut holder) = computers.open(0);
        if statements_come_first {
            holder.give(&statements);
        }
        holder.write(&vec![b'x'; 1_000_000]);
        let mut sent = frames_during(&mut holder, 0..=1_000);
        if !statements_come_first {
            holder.give(&statements);
        }
        sent.extend(frames_during(&mut holder, 1_050..=30_000));
        let bytes = sent.iter().map(Vec::len).sum::<usize>();
        assert!(bytes <= MOST_BYTES_ON_THE_WAY, "{bytes}");

        viewer.write(b"\x03");
        let events = pass(&mut viewer, &mut holder, 30_000);
        assert_eq!(handles(&mut holder, &events, 30_000), b"\x03");
        let mut events = sent
            .iter()
            .flat_map(|frame| viewer.receive(frame, 30_500))
            .collect::<Vec<_>>();
        assert_eq!(viewer.frames_on_the_way(), 1);
        events.extend(pass(&mut holder, &mut viewer, 30_500));
        assert_eq!(viewer.frames_on_the_way(), 0);

        let before = handles(&mut viewer, &events, 30_500).len();
        pass(&mut viewer, &mut holder, 30_500);
        events.extend(pass(&mut holder, &mut viewer, 30_500));
        assert!(data_in(&events).len() > before);
        assert!(events.contains(&ChannelEvent::Statements(statements.clone())));
    }
}

#[test]
fn the_end_of_the_channel_goes_while_the_viewer_acknowledges_nothing() {
    let (mut viewer, mut holder) = two_computers().open(0);
    holder.write(&vec![b'x'; 1_000_000]);
    for frame in frames_during(&mut holder, 0..=30_000) {
        viewer.receive(&frame, 30_000);
    }
    holder.end(EndReason::TakenOffTheList);
    assert_eq!(
        pass(&mut holder, &mut viewer, 30_000),
        [ChannelEvent::Ended(EndReason::TakenOffTheList)]
    );
}

#[test]
fn a_key_passes_while_the_output_waits_for_a_slow_viewer() {
    let (mut viewer, mut holder) = two_computers().open(0);
    holder.write(&vec![b'x'; 1_000_000]);
    let mut on_the_way = 0;
    for now in (0..1_000).step_by(50) {
        on_the_way += data_in(&pass(&mut holder, &mut viewer, now)).len();
    }
    assert!(on_the_way <= MOST_BYTES_ON_THE_WAY);
    assert!(holder.bytes_not_sent() >= 1_000_000 - MOST_BYTES_ON_THE_WAY);

    viewer.write(b"\x03");
    let events = pass(&mut viewer, &mut holder, 1_000);
    assert_eq!(data_in(&events), b"\x03");
}

#[test]
fn an_acknowledgement_goes_after_half_a_second_64_kib_or_25_frames() {
    let (mut viewer, mut holder) = two_computers().open(0);
    viewer.write(b"key");
    let events = pass(&mut viewer, &mut holder, 0);
    assert_eq!(handles(&mut holder, &events, 0), b"key");
    assert_eq!(frames_of(&mut holder, 499).len(), 0);
    assert_eq!(viewer.frames_on_the_way(), 1);
    pass(&mut holder, &mut viewer, 500);
    assert_eq!(viewer.frames_on_the_way(), 0);

    viewer.write(&vec![b'x'; 65_536]);
    let events = pass(&mut viewer, &mut holder, 1_000);
    handles(&mut holder, &events, 1_000);
    pass(&mut holder, &mut viewer, 1_000);
    assert_eq!(viewer.frames_on_the_way(), 0);

    for count in 1..=25 {
        viewer.write(b"key");
        let events = pass(&mut viewer, &mut holder, 2_000);
        handles(&mut holder, &events, 2_000);
        pass(&mut holder, &mut viewer, 2_000);
        assert_eq!(viewer.frames_on_the_way(), count % 25);
    }
}

#[test]
fn a_frame_is_acknowledged_after_all_of_it_was_handled() {
    let (mut viewer, mut holder) = two_computers().open(0);
    viewer.write(b"first");
    pass(&mut viewer, &mut holder, 0);
    viewer.write(b"second");
    pass(&mut viewer, &mut holder, 0);
    for (handled, left) in [(4, 2), (1, 1), (5, 1), (1, 0)] {
        holder.handled(handled, 0);
        pass(&mut holder, &mut viewer, 500);
        assert_eq!(viewer.frames_on_the_way(), left);
    }
}
